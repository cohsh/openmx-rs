// Original source: source/EGAC_DFT.c.
// /**********************************************************************
//   EGAC_DFT.c:
//
//    EGAC_DFT.c is a subroutine to perform a divide and conquer method
//    of embedding Green functions with analytic continuation.
//
//   Log of EGAC_DFT.c:
//
//      10/Nov/2017  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    fn qsort_double(
        n: ::core::ffi::c_long,
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    );
    fn GN2N_EGAC(GN: ::core::ffi::c_int, N3: *mut ::core::ffi::c_int);
    fn sgn(nu: ::core::ffi::c_double) -> ::core::ffi::c_double;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    fn zgemm_(
        TRANSA: *mut ::core::ffi::c_char,
        TRANSB: *mut ::core::ffi::c_char,
        M: *mut ::core::ffi::c_int,
        N: *mut ::core::ffi::c_int,
        K: *mut ::core::ffi::c_int,
        alpha: *mut dcomplex,
        A: *mut dcomplex,
        LDA: *mut ::core::ffi::c_int,
        B: *mut dcomplex,
        LDB: *mut ::core::ffi::c_int,
        beta: *mut dcomplex,
        C: *mut dcomplex,
        LDC: *mut ::core::ffi::c_int,
    );
    fn Lapack_LU_Zinverse(_: ::core::ffi::c_int, _: *mut dcomplex) -> ::core::ffi::c_int;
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn EGAC_DFT(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut time0: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    dtime(&raw mut TStime);
    if SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_10421: {
            EGAC_Col(mode, SCF_iter, Hks, OLP0, CDM, EDM, Eele0, Eele1);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10424: {}
    }
    dtime(&raw mut TEtime);
    time0 = TEtime - TStime;
    return time0;
}
unsafe extern "C" fn EGAC_Col(
    mut mode: *mut ::core::ffi::c_char,
    mut SCF_iter: ::core::ffi::c_int,
    mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut OLP0: *mut *mut *mut *mut ::core::ffi::c_double,
    mut CDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut Eele0: *mut ::core::ffi::c_double,
    mut Eele1: *mut ::core::ffi::c_double,
) {
    static mut firsttime: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Lc_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut job_id: ::core::ffi::c_int = 0;
    let mut job_gid: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut lpole: ::core::ffi::c_int = 0;
    let mut pole: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MP_A: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ga_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_ga_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut GA: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut GB: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut B: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Mat: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut Mat2: *mut dcomplex = ::core::ptr::null_mut::<dcomplex>();
    let mut wan: ::core::ffi::c_int = 0;
    let mut iter_calc_G: ::core::ffi::c_int = 0;
    let mut iter_ChemP: ::core::ffi::c_int = 0;
    let mut end_outer_flag: ::core::ffi::c_int = 0;
    let mut end_inner_flag: ::core::ffi::c_int = 0;
    let mut norecalc_flag: ::core::ffi::c_int = 0;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut Trial_ChemP: ::core::ffi::c_double = 0.;
    let mut Nele: ::core::ffi::c_double = 0.;
    let mut Nele_prev: ::core::ffi::c_double = 0.;
    let mut x3: ::core::ffi::c_double = 0.;
    let mut y3: ::core::ffi::c_double = 0.;
    static mut pTrial_ChemP: [::core::ffi::c_double; 4] = [0.; 4];
    static mut pDiff_Num: [::core::ffi::c_double; 5] = [0.; 5];
    static mut DeltaMu: [::core::ffi::c_double; 7] = [0.; 7];
    static mut DeltaN: [::core::ffi::c_double; 3] = [0.; 3];
    static mut DeltaNp: [::core::ffi::c_double; 3] = [0.; 3];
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
    tmp_array = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Max_Snd_OLP_EGAC_Size as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_array2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Max_Rcv_OLP_EGAC_Size as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ga_array = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Max_Snd_GA_EGAC_Size as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    tmp_ga_array2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Max_Rcv_GA_EGAC_Size as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    MP_A = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::Max_ONAN as size_t),
    ) as *mut ::core::ffi::c_int;
    GA = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t)
            .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t),
    ) as *mut dcomplex;
    GB = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t)
            .wrapping_mul(CGlobals::Max_dim_GD_EGAC as size_t),
    ) as *mut dcomplex;
    B = malloc(
        (::core::mem::size_of::<dcomplex>() as size_t)
            .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t)
            .wrapping_mul(CGlobals::Max_dim_GD_EGAC as size_t),
    ) as *mut dcomplex;
    if CGlobals::Max_dim_GA_EGAC < CGlobals::Max_dim_GD_EGAC {
        'port_c_scope_20758: {
            Mat = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GD_EGAC as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GD_EGAC as size_t),
            ) as *mut dcomplex;
            Mat2 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GD_EGAC as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GD_EGAC as size_t),
            ) as *mut dcomplex;
        }
    } else {
        'port_c_scope_20759: {
            Mat = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t),
            ) as *mut dcomplex;
            Mat2 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t)
                    .wrapping_mul(CGlobals::Max_dim_GA_EGAC as size_t),
            ) as *mut dcomplex;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_20482: {
            'port_c_scope_20483: {
                job_id = 0 as ::core::ffi::c_int;
                while job_id < CGlobals::EGAC_Num {
                    'port_c_scope_20573: {
                        job_gid = job_id + *CGlobals::EGAC_Top.offset(myid as isize);
                        GN2N_EGAC(job_gid, &raw mut N3 as *mut ::core::ffi::c_int);
                        Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                        'port_c_scope_20579: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_20583: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                    'port_c_scope_20587: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_20591: {
                                                'port_c_scope_20592: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < tno2 {
                                                        'port_c_scope_20596: {
                                                            (*(*(*(*CGlobals::GD_EGAC
                                                                .offset(job_id as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .r = 0.0f64;
                                                            (*(*(*(*CGlobals::GD_EGAC
                                                                .offset(job_id as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .i = 0.0f64;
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
                    job_id += 1;
                }
            }
            'port_c_scope_20484: {
                m = 0 as ::core::ffi::c_int;
                while m < CGlobals::DIIS_History_EGAC {
                    'port_c_scope_20488: {
                        'port_c_scope_20489: {
                            job_id = 0 as ::core::ffi::c_int;
                            while job_id < CGlobals::EGAC_Num {
                                'port_c_scope_20493: {
                                    'port_c_scope_20494: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::dim_GD_EGAC.offset(job_id as isize)
                                            * *CGlobals::dim_GD_EGAC.offset(job_id as isize)
                                        {
                                            'port_c_scope_20498: {
                                                (*(*(*CGlobals::Sigma_EGAC.offset(m as isize))
                                                    .offset(job_id as isize))
                                                .offset(i as isize))
                                                .r = 0.0f64;
                                                (*(*(*CGlobals::Sigma_EGAC.offset(m as isize))
                                                    .offset(job_id as isize))
                                                .offset(i as isize))
                                                .i = 0.0f64;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                job_id += 1;
                            }
                        }
                    }
                    m += 1;
                }
            }
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10492: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19917: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if *CGlobals::Num_Snd_HS_EGAC.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                    'port_c_scope_20210: {
                        size1 = *CGlobals::Snd_OLP_EGAC_Size.offset(IDS as isize)
                            * (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int);
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_20213: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_20249: {
                                    'port_c_scope_20250: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::Num_Snd_HS_EGAC.offset(IDS as isize) {
                                            'port_c_scope_20254: {
                                                Mc_AN = *(*CGlobals::Indx_Snd_HS_EGAC
                                                    .offset(IDS as isize))
                                                .offset(n as isize);
                                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                Cwan =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                                'port_c_scope_20259: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_20263: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize);
                                                            'port_c_scope_20267: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno1 {
                                                                    'port_c_scope_20271: {
                                                                        'port_c_scope_20272: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_20276: {
                                                                                    *tmp_array.offset(num as isize) = *(*(*(*(*Hks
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
                                            }
                                            n += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        if ID != 0 as ::core::ffi::c_int {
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
                }
                if *CGlobals::Num_Rcv_HS_EGAC.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                    'port_c_scope_19945: {
                        size2 = *CGlobals::Rcv_OLP_EGAC_Size.offset(IDR as isize)
                            * (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int);
                        if ID != 0 as ::core::ffi::c_int {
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
                        } else {
                            'port_c_scope_20133: {
                                'port_c_scope_20134: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < size2 {
                                        *tmp_array2.offset(i as isize) =
                                            *tmp_array.offset(i as isize);
                                        i += 1;
                                    }
                                }
                            }
                        }
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_19949: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_19953: {
                                    Lc_AN = *CGlobals::Top_Index_HS_EGAC.offset(IDR as isize);
                                    'port_c_scope_19955: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::Num_Rcv_HS_EGAC.offset(IDR as isize) {
                                            'port_c_scope_19959: {
                                                Gc_AN = *(*CGlobals::Indx_Rcv_HS_EGAC
                                                    .offset(IDR as isize))
                                                .offset(n as isize);
                                                Cwan =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                                'port_c_scope_19963: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_19970: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize);
                                                            'port_c_scope_19974: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno1 {
                                                                    'port_c_scope_19978: {
                                                                        'port_c_scope_19979: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_19983: {
                                                                                    *(*(*(*(*CGlobals::H_EGAC.offset(spin as isize))
                                                                                        .offset(Lc_AN as isize))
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
                                                Lc_AN += 1;
                                            }
                                            n += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                    }
                }
                if *CGlobals::Num_Snd_HS_EGAC.offset(IDS as isize) != 0 as ::core::ffi::c_int
                    && ID != 0 as ::core::ffi::c_int
                {
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            ID += 1;
        }
    }
    if SCF_iter == 1 as ::core::ffi::c_int {
        'port_c_scope_19386: {
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_19388: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_19392: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if *CGlobals::Num_Snd_HS_EGAC.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19663: {
                                size1 = *CGlobals::Snd_OLP_EGAC_Size.offset(IDS as isize);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_19666: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::Num_Snd_HS_EGAC.offset(IDS as isize) {
                                        'port_c_scope_19702: {
                                            Mc_AN = *(*CGlobals::Indx_Snd_HS_EGAC
                                                .offset(IDS as isize))
                                            .offset(n as isize);
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_19707: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_19711: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_19715: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_19719: {
                                                                    'port_c_scope_19720: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_19724: {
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
                                if ID != 0 as ::core::ffi::c_int {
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
                        }
                        if *CGlobals::Num_Rcv_HS_EGAC.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19420: {
                                size2 = *CGlobals::Rcv_OLP_EGAC_Size.offset(IDR as isize);
                                if ID != 0 as ::core::ffi::c_int {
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
                                } else {
                                    'port_c_scope_19592: {
                                        'port_c_scope_19593: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < size2 {
                                                *tmp_array2.offset(i as isize) =
                                                    *tmp_array.offset(i as isize);
                                                i += 1;
                                            }
                                        }
                                    }
                                }
                                num = 0 as ::core::ffi::c_int;
                                Lc_AN = *CGlobals::Top_Index_HS_EGAC.offset(IDR as isize);
                                'port_c_scope_19425: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::Num_Rcv_HS_EGAC.offset(IDR as isize) {
                                        'port_c_scope_19429: {
                                            Gc_AN = *(*CGlobals::Indx_Rcv_HS_EGAC
                                                .offset(IDR as isize))
                                            .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_19433: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_19441: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_19445: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_19449: {
                                                                    'port_c_scope_19450: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_19454: {
                                                                                *(*(*(*CGlobals::OLP_EGAC.offset(Lc_AN as isize))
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
                                            Lc_AN += 1;
                                        }
                                        n += 1;
                                    }
                                }
                            }
                        }
                        if *CGlobals::Num_Snd_HS_EGAC.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                            && ID != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    TZ = 0.0f64;
    'port_c_scope_10495: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_19351: {
                wan = *CGlobals::WhatSpecies.offset(i as isize);
                TZ = TZ + *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            i += 1;
        }
    }
    Trial_ChemP = CGlobals::ChemP;
    iter_ChemP = 1 as ::core::ffi::c_int;
    end_outer_flag = 0 as ::core::ffi::c_int;
    if strcasecmp(
        mode,
        b"oneshot\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11332: {
            loop {
                'port_c_scope_19053: {
                    iter_calc_G = 1 as ::core::ffi::c_int;
                    end_inner_flag = 0 as ::core::ffi::c_int;
                    norecalc_flag = 0 as ::core::ffi::c_int;
                    Nele_prev = 0.0f64;
                    loop {
                        'port_c_scope_19163: {
                            if iter_ChemP == 1 as ::core::ffi::c_int
                                && iter_calc_G <= 4 as ::core::ffi::c_int
                            {
                                'port_c_scope_19240: {
                                    Calc_GF(
                                        b"recalc\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        myid,
                                        numprocs,
                                        tmp_ga_array,
                                        tmp_ga_array2,
                                        MP,
                                        MP_A,
                                        GA,
                                        GB,
                                        B,
                                        Mat,
                                        Mat2,
                                        Trial_ChemP,
                                    );
                                }
                            } else {
                                'port_c_scope_19241: {
                                    Calc_GF(
                                        b"norecalc\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        myid,
                                        numprocs,
                                        tmp_ga_array,
                                        tmp_ga_array2,
                                        MP,
                                        MP_A,
                                        GA,
                                        GB,
                                        B,
                                        Mat,
                                        Mat2,
                                        Trial_ChemP,
                                    );
                                    norecalc_flag = 1 as ::core::ffi::c_int;
                                }
                            }
                            Nele = Calc_Number_of_Electrons();
                            if myid == Host_ID {
                                'port_c_scope_19216: {
                                    printf(
                                        b"GGG iter_ChemP=%3d iter_calc_G=%2d Trial_ChemP=%15.12f Nele=%15.12f\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        iter_ChemP,
                                        iter_calc_G,
                                        Trial_ChemP,
                                        Nele,
                                    );
                                }
                            }
                            if fabs(Nele - Nele_prev) < 1.0e-8f64 {
                                'port_c_scope_19186: {
                                    end_inner_flag = 1 as ::core::ffi::c_int;
                                }
                            } else if CGlobals::scf_GF_EGAC == 0 as ::core::ffi::c_int
                                && norecalc_flag == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_19189: {
                                    end_inner_flag = 1 as ::core::ffi::c_int;
                                }
                            }
                            Nele_prev = Nele;
                            iter_calc_G += 1;
                        }
                        if !(iter_calc_G < 50 as ::core::ffi::c_int
                            && end_inner_flag == 0 as ::core::ffi::c_int)
                        {
                            break;
                        }
                    }
                    x3 = Trial_ChemP;
                    y3 = -TZ + Nele + CGlobals::system_charge;
                    pTrial_ChemP[3 as ::core::ffi::c_int as usize] = x3;
                    pDiff_Num[3 as ::core::ffi::c_int as usize] = y3;
                    Trial_ChemP = Find_Trial_ChemP_by_Muller(
                        SCF_iter,
                        iter_ChemP,
                        &raw mut pTrial_ChemP as *mut ::core::ffi::c_double,
                        &raw mut pDiff_Num as *mut ::core::ffi::c_double,
                        &raw mut DeltaMu as *mut ::core::ffi::c_double,
                        &raw mut DeltaN as *mut ::core::ffi::c_double,
                        &raw mut DeltaNp as *mut ::core::ffi::c_double,
                    );
                    if fabs(y3) < 1.0e-8f64
                        || fabs(y3) < 1.0e-7f64 && SCF_iter < 5 as ::core::ffi::c_int
                        || fabs(Trial_ChemP - x3) < 1.0e-10f64
                    {
                        'port_c_scope_19075: {
                            end_outer_flag = 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_19076: {
                            iter_ChemP += 1;
                        }
                    }
                }
                if !(iter_ChemP < 20 as ::core::ffi::c_int
                    && end_outer_flag == 0 as ::core::ffi::c_int)
                {
                    break;
                }
            }
        }
    } else if strcasecmp(mode, b"force\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11335: {
            Calc_GF(
                b"force\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                myid,
                numprocs,
                tmp_ga_array,
                tmp_ga_array2,
                MP,
                MP_A,
                GA,
                GB,
                B,
                Mat,
                Mat2,
                Trial_ChemP,
            );
        }
    } else if strcasecmp(mode, b"scf\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11338: {
            loop {
                'port_c_scope_11340: {
                    iter_calc_G = 1 as ::core::ffi::c_int;
                    end_inner_flag = 0 as ::core::ffi::c_int;
                    norecalc_flag = 0 as ::core::ffi::c_int;
                    Nele_prev = 0.0f64;
                    loop {
                        'port_c_scope_14687: {
                            if CGlobals::scf_GF_EGAC == 0 as ::core::ffi::c_int {
                                'port_c_scope_15017: {
                                    if SCF_iter == 1 as ::core::ffi::c_int
                                        && iter_ChemP == 1 as ::core::ffi::c_int
                                        && iter_calc_G <= 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_18859: {
                                            Calc_GF(
                                                b"recalc_nomix\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                myid,
                                                numprocs,
                                                tmp_ga_array,
                                                tmp_ga_array2,
                                                MP,
                                                MP_A,
                                                GA,
                                                GB,
                                                B,
                                                Mat,
                                                Mat2,
                                                Trial_ChemP,
                                            );
                                        }
                                    } else if SCF_iter <= 4 as ::core::ffi::c_int
                                        && iter_ChemP <= 1 as ::core::ffi::c_int
                                        && iter_calc_G <= 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_18862: {
                                            Calc_GF(
                                                b"recalc\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                myid,
                                                numprocs,
                                                tmp_ga_array,
                                                tmp_ga_array2,
                                                MP,
                                                MP_A,
                                                GA,
                                                GB,
                                                B,
                                                Mat,
                                                Mat2,
                                                Trial_ChemP,
                                            );
                                        }
                                    } else {
                                        'port_c_scope_18863: {
                                            Calc_GF(
                                                b"norecalc\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                myid,
                                                numprocs,
                                                tmp_ga_array,
                                                tmp_ga_array2,
                                                MP,
                                                MP_A,
                                                GA,
                                                GB,
                                                B,
                                                Mat,
                                                Mat2,
                                                Trial_ChemP,
                                            );
                                            norecalc_flag = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_15018: {
                                    if SCF_iter == 1 as ::core::ffi::c_int
                                        && iter_ChemP == 1 as ::core::ffi::c_int
                                        && iter_calc_G <= 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_15021: {
                                            Calc_GF(
                                                b"recalc_nomix\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                myid,
                                                numprocs,
                                                tmp_ga_array,
                                                tmp_ga_array2,
                                                MP,
                                                MP_A,
                                                GA,
                                                GB,
                                                B,
                                                Mat,
                                                Mat2,
                                                Trial_ChemP,
                                            );
                                        }
                                    } else {
                                        'port_c_scope_15022: {
                                            Calc_GF(
                                                b"recalc\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                myid,
                                                numprocs,
                                                tmp_ga_array,
                                                tmp_ga_array2,
                                                MP,
                                                MP_A,
                                                GA,
                                                GB,
                                                B,
                                                Mat,
                                                Mat2,
                                                Trial_ChemP,
                                            );
                                        }
                                    }
                                }
                            }
                            Nele = Calc_Number_of_Electrons();
                            if myid == Host_ID {
                                'port_c_scope_14744: {
                                    printf(
                                        b"GGG iter_ChemP=%3d iter_calc_G=%2d Trial_ChemP=%15.12f Nele=%15.12f\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        iter_ChemP,
                                        iter_calc_G,
                                        Trial_ChemP,
                                        Nele,
                                    );
                                }
                            }
                            if fabs(Nele - Nele_prev) < 1.0e-8f64 {
                                'port_c_scope_14713: {
                                    end_inner_flag = 1 as ::core::ffi::c_int;
                                }
                            } else if CGlobals::scf_GF_EGAC == 0 as ::core::ffi::c_int
                                && norecalc_flag == 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_14716: {
                                    end_inner_flag = 1 as ::core::ffi::c_int;
                                }
                            }
                            Nele_prev = Nele;
                            iter_calc_G += 1;
                        }
                        if !(iter_calc_G < 50 as ::core::ffi::c_int
                            && end_inner_flag == 0 as ::core::ffi::c_int)
                        {
                            break;
                        }
                    }
                    x3 = Trial_ChemP;
                    y3 = -TZ + Nele + CGlobals::system_charge;
                    pTrial_ChemP[3 as ::core::ffi::c_int as usize] = x3;
                    pDiff_Num[3 as ::core::ffi::c_int as usize] = y3;
                    Trial_ChemP = Find_Trial_ChemP_by_Muller(
                        SCF_iter,
                        iter_ChemP,
                        &raw mut pTrial_ChemP as *mut ::core::ffi::c_double,
                        &raw mut pDiff_Num as *mut ::core::ffi::c_double,
                        &raw mut DeltaMu as *mut ::core::ffi::c_double,
                        &raw mut DeltaN as *mut ::core::ffi::c_double,
                        &raw mut DeltaNp as *mut ::core::ffi::c_double,
                    );
                    if fabs(y3) < 1.0e-9f64
                        || fabs(y3) < 1.0e-7f64 && SCF_iter < 5 as ::core::ffi::c_int
                        || fabs(Trial_ChemP - x3) < 1.0e-10f64
                    {
                        'port_c_scope_11364: {
                            end_outer_flag = 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_11365: {
                            iter_ChemP += 1;
                        }
                    }
                }
                if !(iter_ChemP < 20 as ::core::ffi::c_int
                    && end_outer_flag == 0 as ::core::ffi::c_int)
                {
                    break;
                }
            }
        }
    }
    CGlobals::ChemP = Trial_ChemP;
    'port_c_scope_10501: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_11178: {
                'port_c_scope_11179: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_11183: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                            'port_c_scope_11187: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_11191: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                        'port_c_scope_11195: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_11199: {
                                                    'port_c_scope_11200: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_11204: {
                                                                *(*(*(*(*CDM
                                                                    .offset(spin as isize))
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
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_10503: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_10596: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if *CGlobals::Num_Snd_DM_EGAC.offset(IDS as isize) != 0 as ::core::ffi::c_int {
                    'port_c_scope_10906: {
                        size1 = *CGlobals::Snd_DM_EGAC_Size.offset(IDS as isize);
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_10909: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_10947: {
                                    'port_c_scope_10948: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::Num_Snd_DM_EGAC.offset(IDS as isize) {
                                            'port_c_scope_10952: {
                                                Gc_AN = *(*CGlobals::Indx_Snd_DM_EGAC
                                                    .offset(IDS as isize))
                                                .offset(n as isize);
                                                Mc_AN = *CGlobals::G2M_DM_Snd_EGAC
                                                    .offset(Gc_AN as isize);
                                                Cwan =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                                'port_c_scope_10957: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_10961: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize);
                                                            'port_c_scope_10965: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno1 {
                                                                    'port_c_scope_10969: {
                                                                        'port_c_scope_10970: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_10974: {
                                                                                    *tmp_array.offset(num as isize) = *(*(*(*(*CGlobals::DM_Snd_EGAC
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
                                            }
                                            n += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        if ID != 0 as ::core::ffi::c_int {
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
                }
                if *CGlobals::Num_Rcv_DM_EGAC.offset(IDR as isize) != 0 as ::core::ffi::c_int {
                    'port_c_scope_10629: {
                        size2 = *CGlobals::Rcv_DM_EGAC_Size.offset(IDR as isize);
                        if ID != 0 as ::core::ffi::c_int {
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
                        } else {
                            'port_c_scope_10829: {
                                'port_c_scope_10830: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < size2 {
                                        *tmp_array2.offset(i as isize) =
                                            *tmp_array.offset(i as isize);
                                        i += 1;
                                    }
                                }
                            }
                        }
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_10633: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_10637: {
                                    'port_c_scope_10638: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < *CGlobals::Num_Rcv_DM_EGAC.offset(IDR as isize) {
                                            'port_c_scope_10642: {
                                                Gc_AN = *(*CGlobals::Indx_Rcv_DM_EGAC
                                                    .offset(IDR as isize))
                                                .offset(n as isize);
                                                Mc_AN = *CGlobals::F_G2M.offset(Gc_AN as isize);
                                                Cwan =
                                                    *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                                'port_c_scope_10647: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_10651: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Hwan = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            tno2 = *CGlobals::Spe_Total_CNO
                                                                .offset(Hwan as isize);
                                                            'port_c_scope_10655: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno1 {
                                                                    'port_c_scope_10659: {
                                                                        'port_c_scope_10660: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < tno2 {
                                                                                'port_c_scope_10664: {
                                                                                    *(*(*(*(*CDM.offset(spin as isize)).offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize) += *tmp_array2.offset(num as isize);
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
                                spin += 1;
                            }
                        }
                    }
                }
                if *CGlobals::Num_Snd_DM_EGAC.offset(IDS as isize) != 0 as ::core::ffi::c_int
                    && ID != 0 as ::core::ffi::c_int
                {
                    MPI_Wait(&raw mut request, &raw mut stat);
                }
            }
            ID += 1;
        }
    }
    free(tmp_array as *mut ::core::ffi::c_void);
    free(tmp_array2 as *mut ::core::ffi::c_void);
    free(tmp_ga_array as *mut ::core::ffi::c_void);
    free(tmp_ga_array2 as *mut ::core::ffi::c_void);
    free(MP_A as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    free(GA as *mut ::core::ffi::c_void);
    free(GB as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(Mat as *mut ::core::ffi::c_void);
    free(Mat2 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_GF(
    mut mode: *mut ::core::ffi::c_char,
    mut myid: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut tmp_ga_array: *mut ::core::ffi::c_double,
    mut tmp_ga_array2: *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut MP_A: *mut ::core::ffi::c_int,
    mut GA: *mut dcomplex,
    mut GB: *mut dcomplex,
    mut B: *mut dcomplex,
    mut Mat: *mut dcomplex,
    mut Mat2: *mut dcomplex,
    mut Trial_ChemP: ::core::ffi::c_double,
) {
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut j0: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut job_id: ::core::ffi::c_int = 0;
    let mut job_gid: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut N3: [::core::ffi::c_int; 4] = [0; 4];
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut lpole: ::core::ffi::c_int = 0;
    let mut pole: ::core::ffi::c_int = 0;
    let mut sigma_loop: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut N: ::core::ffi::c_int = 0;
    let mut K: ::core::ffi::c_int = 0;
    let mut LDA: ::core::ffi::c_int = 0;
    let mut LDB: ::core::ffi::c_int = 0;
    let mut LDC: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut dim_matD: ::core::ffi::c_int = 0;
    let mut dim_matA: ::core::ffi::c_int = 0;
    let mut nanchar: [::core::ffi::c_char; 300] = [0; 300];
    let mut al: dcomplex = dcomplex { r: 0., i: 0. };
    let mut be: dcomplex = dcomplex { r: 0., i: 0. };
    let mut alpha: dcomplex = dcomplex { r: 0., i: 0. };
    let mut weight: dcomplex = dcomplex { r: 0., i: 0. };
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    if strcasecmp(mode, b"recalc\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(
            mode,
            b"recalc_nomix\0" as *const u8 as *const ::core::ffi::c_char,
        ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_18139: {
            tag = 999 as ::core::ffi::c_int;
            'port_c_scope_18141: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18145: {
                        IDS = (myid + ID) % numprocs;
                        IDR = (myid - ID + numprocs) % numprocs;
                        if *CGlobals::Num_Snd_GA_EGAC.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_18482: {
                                size1 = *CGlobals::Snd_GA_EGAC_Size.offset(IDS as isize);
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_18485: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m < *CGlobals::Num_Snd_GA_EGAC.offset(IDS as isize) {
                                        'port_c_scope_18524: {
                                            n = *(*CGlobals::Indx_Snd_GA_EGAC.offset(IDS as isize))
                                                .offset(m as isize);
                                            GN2N_EGAC(n, &raw mut N3 as *mut ::core::ffi::c_int);
                                            job_id = n - *CGlobals::EGAC_Top.offset(myid as isize);
                                            Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_18531: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN
                                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_18535: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_18539: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_18543: {
                                                                    'port_c_scope_18544: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_18548: {
                                                                                *tmp_ga_array.offset(num as isize) = (*(*(*(*CGlobals::GD_EGAC
                                                                                    .offset(job_id as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .r;
                                                                                num += 1;
                                                                                *tmp_ga_array.offset(num as isize) = (*(*(*(*CGlobals::GD_EGAC
                                                                                    .offset(job_id as isize))
                                                                                    .offset(h_AN as isize))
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
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        m += 1;
                                    }
                                }
                                if ID != 0 as ::core::ffi::c_int {
                                    MPI_Isend(
                                        tmp_ga_array.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_void,
                                        size1 * 2 as ::core::ffi::c_int,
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
                        }
                        if *CGlobals::Num_Rcv_GA_EGAC.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_18177: {
                                size2 = *CGlobals::Rcv_GA_EGAC_Size.offset(IDR as isize);
                                if ID != 0 as ::core::ffi::c_int {
                                    MPI_Recv(
                                        tmp_ga_array2.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        size2 * 2 as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        IDR,
                                        tag,
                                        CGlobals::mpi_comm_level1,
                                        &raw mut stat,
                                    );
                                } else {
                                    'port_c_scope_18404: {
                                        'port_c_scope_18405: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < size2 * 2 as ::core::ffi::c_int {
                                                *tmp_ga_array2.offset(i as isize) =
                                                    *tmp_ga_array.offset(i as isize);
                                                i += 1;
                                            }
                                        }
                                    }
                                }
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_18181: {
                                    m = 0 as ::core::ffi::c_int;
                                    while m < *CGlobals::Num_Rcv_GA_EGAC.offset(IDR as isize) {
                                        'port_c_scope_18185: {
                                            k = *CGlobals::Top_Index_GA_EGAC.offset(IDR as isize)
                                                + m;
                                            job_gid = *(*CGlobals::Indx_Rcv_GA_EGAC
                                                .offset(IDR as isize))
                                            .offset(m as isize);
                                            GN2N_EGAC(
                                                job_gid,
                                                &raw mut N3 as *mut ::core::ffi::c_int,
                                            );
                                            Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_18192: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN
                                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_18196: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_18200: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_18204: {
                                                                    'port_c_scope_18205: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_18209: {
                                                                                (*(*(*(*CGlobals::GA_EGAC.offset(k as isize)).offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .r = *tmp_ga_array2.offset(num as isize);
                                                                                num += 1;
                                                                                (*(*(*(*CGlobals::GA_EGAC.offset(k as isize)).offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .i = *tmp_ga_array2.offset(num as isize);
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
                                        m += 1;
                                    }
                                }
                            }
                        }
                        if *CGlobals::Num_Snd_GA_EGAC.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                            && ID != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_15086: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_17991: {
                'port_c_scope_17992: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN < CGlobals::Matomnum_DM_Snd_EGAC {
                        'port_c_scope_17996: {
                            Gc_AN = *CGlobals::M2G_DM_Snd_EGAC.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                            'port_c_scope_18000: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_18004: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                        'port_c_scope_18008: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_18012: {
                                                    'port_c_scope_18013: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_18017: {
                                                                *(*(*(*(*CGlobals::DM_Snd_EGAC
                                                                    .offset(spin as isize))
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
    'port_c_scope_15087: {
        job_id = 0 as ::core::ffi::c_int;
        while job_id < CGlobals::EGAC_Num {
            'port_c_scope_15091: {
                job_gid = job_id + *CGlobals::EGAC_Top.offset(myid as isize);
                GN2N_EGAC(job_gid, &raw mut N3 as *mut ::core::ffi::c_int);
                Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                spin = N3[2 as ::core::ffi::c_int as usize];
                pole = N3[3 as ::core::ffi::c_int as usize];
                if *CGlobals::EGAC_method.offset(pole as isize) == 1 as ::core::ffi::c_int {
                    'port_c_scope_17806: {
                        alpha.r = Trial_ChemP
                            + (*CGlobals::EGAC_zp.offset(pole as isize)).r / CGlobals::Beta;
                        alpha.i = (*CGlobals::EGAC_zp.offset(pole as isize)).i / CGlobals::Beta;
                        weight.r =
                            -2.0f64 * (*CGlobals::EGAC_Rp.offset(pole as isize)).r / CGlobals::Beta;
                        weight.i =
                            -2.0f64 * (*CGlobals::EGAC_Rp.offset(pole as isize)).i / CGlobals::Beta;
                    }
                } else if *CGlobals::EGAC_method.offset(pole as isize) == 2 as ::core::ffi::c_int {
                    'port_c_scope_17809: {
                        alpha.r = (*CGlobals::EGAC_zp.offset(pole as isize)).r;
                        alpha.i = (*CGlobals::EGAC_zp.offset(pole as isize)).i;
                        weight.r = (*CGlobals::EGAC_Rp.offset(pole as isize)).r;
                        weight.i = (*CGlobals::EGAC_Rp.offset(pole as isize)).i;
                    }
                }
                dim_matD = 0 as ::core::ffi::c_int;
                'port_c_scope_15099: {
                    i = 0 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_17740: {
                            *MP.offset(i as isize) = dim_matD;
                            Gi = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gi as isize);
                            dim_matD += *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                        }
                        i += 1;
                    }
                }
                dim_matA = 0 as ::core::ffi::c_int;
                'port_c_scope_15101: {
                    i0 = 0 as ::core::ffi::c_int;
                    while i0 < *CGlobals::ONAN.offset(Gc_AN as isize) {
                        'port_c_scope_17681: {
                            *MP_A.offset(i0 as isize) = dim_matA;
                            ig = *(*CGlobals::natn_onan.offset(Gc_AN as isize)).offset(i0 as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(ig as isize);
                            dim_matA += *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                        }
                        i0 += 1;
                    }
                }
                if strcasecmp(mode, b"recalc\0" as *const u8 as *const ::core::ffi::c_char)
                    == 0 as ::core::ffi::c_int
                    || strcasecmp(
                        mode,
                        b"recalc_nomix\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_16124: {
                        'port_c_scope_16125: {
                            i0 = 0 as ::core::ffi::c_int;
                            while i0 < *CGlobals::ONAN.offset(Gc_AN as isize) {
                                'port_c_scope_17339: {
                                    i = i0
                                        + *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                        + 1 as ::core::ffi::c_int;
                                    ig = *(*CGlobals::natn_onan.offset(Gc_AN as isize))
                                        .offset(i0 as isize);
                                    ian =
                                        *CGlobals::Spe_Total_CNO.offset(
                                            *CGlobals::WhatSpecies.offset(ig as isize) as isize,
                                        );
                                    k = *(*CGlobals::L2L_ONAN.offset(job_id as isize))
                                        .offset(i0 as isize);
                                    Anum = *MP_A.offset(i0 as isize);
                                    'port_c_scope_17345: {
                                        j0 = 0 as ::core::ffi::c_int;
                                        while j0 < *CGlobals::ONAN.offset(Gc_AN as isize) {
                                            'port_c_scope_17349: {
                                                j = j0
                                                    + *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                                                    + 1 as ::core::ffi::c_int;
                                                jg = *(*CGlobals::natn_onan.offset(Gc_AN as isize))
                                                    .offset(j0 as isize);
                                                jan = *CGlobals::Spe_Total_CNO.offset(
                                                    *CGlobals::WhatSpecies.offset(jg as isize)
                                                        as isize,
                                                );
                                                Bnum = *MP_A.offset(j0 as isize);
                                                kl = *(*(*CGlobals::RMI2_EGAC
                                                    .offset(job_id as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_17357: {
                                                        'port_c_scope_17432: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_17436: {
                                                                    'port_c_scope_17437: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < jan {
                                                                            'port_c_scope_17441: {
                                                                                *GA.offset((dim_matA * (Bnum + n) + (Anum + m)) as isize) = *(*(*(*CGlobals::GA_EGAC
                                                                                    .offset(k as isize))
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
                                                } else {
                                                    'port_c_scope_17358: {
                                                        'port_c_scope_17359: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_17363: {
                                                                    'port_c_scope_17364: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < jan {
                                                                            'port_c_scope_17368: {
                                                                                (*GA.offset(
                                                                                    (dim_matA
                                                                                        * (Bnum
                                                                                            + n)
                                                                                        + (Anum
                                                                                            + m))
                                                                                        as isize,
                                                                                ))
                                                                                .r = 0.0f64;
                                                                                (*GA.offset(
                                                                                    (dim_matA
                                                                                        * (Bnum
                                                                                            + n)
                                                                                        + (Anum
                                                                                            + m))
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
                                            j0 += 1;
                                        }
                                    }
                                }
                                i0 += 1;
                            }
                        }
                        'port_c_scope_16126: {
                            i0 = 0 as ::core::ffi::c_int;
                            while i0 < *CGlobals::ONAN.offset(Gc_AN as isize) {
                                'port_c_scope_16963: {
                                    i = i0
                                        + *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                        + 1 as ::core::ffi::c_int;
                                    ig = *(*CGlobals::natn_onan.offset(Gc_AN as isize))
                                        .offset(i0 as isize);
                                    ian =
                                        *CGlobals::Spe_Total_CNO.offset(
                                            *CGlobals::WhatSpecies.offset(ig as isize) as isize,
                                        );
                                    ih = *CGlobals::G2M_EGAC.offset(ig as isize);
                                    Anum = *MP_A.offset(i0 as isize);
                                    'port_c_scope_16969: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j
                                            <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                                        {
                                            'port_c_scope_16973: {
                                                jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(j as isize);
                                                jan = *CGlobals::Spe_Total_CNO.offset(
                                                    *CGlobals::WhatSpecies.offset(jg as isize)
                                                        as isize,
                                                );
                                                Bnum = *MP.offset(j as isize);
                                                kl = *(*(*CGlobals::RMI1_EGAC
                                                    .offset(job_id as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                if 0 as ::core::ffi::c_int <= kl {
                                                    'port_c_scope_16980: {
                                                        'port_c_scope_17055: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_17059: {
                                                                    'port_c_scope_17060: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < jan {
                                                                            'port_c_scope_17064: {
                                                                                (*B.offset((dim_matA * (Bnum + n) + (Anum + m)) as isize))
                                                                                    .r = alpha.r
                                                                                    * *(*(*(*CGlobals::OLP_EGAC.offset(ih as isize)).offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize)
                                                                                    - *(*(*(*(*CGlobals::H_EGAC.offset(spin as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                                (*B.offset((dim_matA * (Bnum + n) + (Anum + m)) as isize))
                                                                                    .i = alpha.i
                                                                                    * *(*(*(*CGlobals::OLP_EGAC.offset(ih as isize)).offset(kl as isize))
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
                                                } else {
                                                    'port_c_scope_16981: {
                                                        'port_c_scope_16982: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_16986: {
                                                                    'port_c_scope_16987: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < jan {
                                                                            'port_c_scope_16991: {
                                                                                (*B.offset(
                                                                                    (dim_matA
                                                                                        * (Bnum
                                                                                            + n)
                                                                                        + (Anum
                                                                                            + m))
                                                                                        as isize,
                                                                                ))
                                                                                .r = 0.0f64;
                                                                                (*B.offset(
                                                                                    (dim_matA
                                                                                        * (Bnum
                                                                                            + n)
                                                                                        + (Anum
                                                                                            + m))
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
                                i0 += 1;
                            }
                        }
                        al.r = 1.0f64;
                        al.i = 0.0f64;
                        be.r = 0.0f64;
                        be.i = 0.0f64;
                        M = dim_matD;
                        N = dim_matA;
                        K = dim_matA;
                        LDA = K;
                        LDB = K;
                        LDC = M;
                        if M != 0 as ::core::ffi::c_int
                            && N != 0 as ::core::ffi::c_int
                            && K != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16874: {
                                zgemm_(
                                    b"T\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut M,
                                    &raw mut N,
                                    &raw mut K,
                                    &raw mut al,
                                    B,
                                    &raw mut LDA,
                                    GA,
                                    &raw mut LDB,
                                    &raw mut be,
                                    Mat,
                                    &raw mut LDC,
                                );
                            }
                        }
                        al.r = 1.0f64;
                        al.i = 0.0f64;
                        be.r = 0.0f64;
                        be.i = 0.0f64;
                        M = dim_matD;
                        N = dim_matD;
                        K = dim_matA;
                        LDA = M;
                        LDB = K;
                        LDC = M;
                        if M != 0 as ::core::ffi::c_int
                            && N != 0 as ::core::ffi::c_int
                            && K != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16751: {
                                zgemm_(
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut M,
                                    &raw mut N,
                                    &raw mut K,
                                    &raw mut al,
                                    Mat,
                                    &raw mut LDA,
                                    B,
                                    &raw mut LDB,
                                    &raw mut be,
                                    Mat2,
                                    &raw mut LDC,
                                );
                            }
                        } else {
                            'port_c_scope_16752: {
                                'port_c_scope_16753: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < dim_matD * dim_matD {
                                        'port_c_scope_16757: {
                                            (*Mat2.offset(i as isize)).r = 0.0f64;
                                            (*Mat2.offset(i as isize)).i = 0.0f64;
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                        al.r = 1.0f64;
                        al.i = 0.0f64;
                        be.r = 0.0f64;
                        be.i = 0.0f64;
                        M = dim_matD;
                        N = dim_matD;
                        K = dim_matD;
                        LDA = K;
                        LDB = K;
                        LDC = M;
                        if M != 0 as ::core::ffi::c_int
                            && N != 0 as ::core::ffi::c_int
                            && K != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16653: {
                                zgemm_(
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut M,
                                    &raw mut N,
                                    &raw mut K,
                                    &raw mut al,
                                    *CGlobals::fGD_EGAC.offset(job_id as isize),
                                    &raw mut LDA,
                                    *(*CGlobals::Sigma_EGAC
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(job_id as isize),
                                    &raw mut LDB,
                                    &raw mut be,
                                    Mat,
                                    &raw mut LDC,
                                );
                            }
                        }
                        'port_c_scope_16160: {
                            i = 0 as ::core::ffi::c_int;
                            while i < dim_matD {
                                'port_c_scope_16609: {
                                    (*Mat.offset((dim_matD * i + i) as isize)).r =
                                        (*Mat.offset((dim_matD * i + i) as isize)).r + 1.0f64;
                                }
                                i += 1;
                            }
                        }
                        Lapack_LU_Zinverse(dim_matD, Mat);
                        'port_c_scope_16162: {
                            m = CGlobals::DIIS_History_EGAC - 1 as ::core::ffi::c_int;
                            while (0 as ::core::ffi::c_int) < m {
                                'port_c_scope_16540: {
                                    'port_c_scope_16541: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < dim_matD * dim_matD {
                                            'port_c_scope_16545: {
                                                *(*(*CGlobals::Sigma_EGAC.offset(m as isize))
                                                    .offset(job_id as isize))
                                                .offset(i as isize) = *(*(*CGlobals::Sigma_EGAC
                                                    .offset(
                                                        (m - 1 as ::core::ffi::c_int) as isize,
                                                    ))
                                                .offset(job_id as isize))
                                                .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                m -= 1;
                            }
                        }
                        al.r = 1.0f64;
                        al.i = 0.0f64;
                        be.r = 0.0f64;
                        be.i = 0.0f64;
                        M = dim_matD;
                        N = dim_matD;
                        K = dim_matD;
                        LDA = K;
                        LDB = K;
                        LDC = M;
                        if M != 0 as ::core::ffi::c_int
                            && N != 0 as ::core::ffi::c_int
                            && K != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16418: {
                                zgemm_(
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    b"N\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    &raw mut M,
                                    &raw mut N,
                                    &raw mut K,
                                    &raw mut al,
                                    Mat2,
                                    &raw mut LDA,
                                    Mat,
                                    &raw mut LDB,
                                    &raw mut be,
                                    *(*CGlobals::Sigma_EGAC
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(job_id as isize),
                                    &raw mut LDC,
                                );
                            }
                        }
                        if strcasecmp(mode, b"recalc\0" as *const u8 as *const ::core::ffi::c_char)
                            == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16176: {
                                Mixing_Sigma(
                                    myid,
                                    numprocs,
                                    job_id,
                                    *CGlobals::EGAC_method.offset(pole as isize),
                                    alpha.i,
                                );
                            }
                        } else if strcasecmp(
                            mode,
                            b"recalc_nomix\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16179: {
                                'port_c_scope_16180: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < dim_matD * dim_matD {
                                        'port_c_scope_16184: {
                                            *(*(*CGlobals::Sigma_EGAC
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(job_id as isize))
                                            .offset(i as isize) = *(*(*CGlobals::Sigma_EGAC
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(job_id as isize))
                                            .offset(i as isize);
                                        }
                                        i += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                'port_c_scope_15103: {
                    i = 0 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_15740: {
                            ig = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            ian = *CGlobals::Spe_Total_CNO
                                .offset(*CGlobals::WhatSpecies.offset(ig as isize) as isize);
                            Anum = *MP.offset(i as isize);
                            ih = *CGlobals::G2M_EGAC.offset(ig as isize);
                            'port_c_scope_15745: {
                                j = 0 as ::core::ffi::c_int;
                                while j
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_15749: {
                                        jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(j as isize);
                                        jan =
                                            *CGlobals::Spe_Total_CNO
                                                .offset(*CGlobals::WhatSpecies.offset(jg as isize)
                                                    as isize);
                                        Bnum = *MP.offset(j as isize);
                                        kl = *(*(*CGlobals::RMI1_EGAC.offset(job_id as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        if 0 as ::core::ffi::c_int <= kl {
                                            'port_c_scope_15756: {
                                                'port_c_scope_15843: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < ian {
                                                        'port_c_scope_15847: {
                                                            'port_c_scope_15848: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < jan {
                                                                    'port_c_scope_15852: {
                                                                        (*(*CGlobals::fGD_EGAC.offset(
                                                                            job_id as isize,
                                                                        ))
                                                                        .offset(
                                                                            (dim_matD * (Bnum + n)
                                                                                + (Anum + m))
                                                                                as isize,
                                                                        ))
                                                                        .r = alpha.r
                                                                            * *(*(*(*CGlobals::OLP_EGAC
                                                                                .offset(
                                                                                    ih as isize,
                                                                                ))
                                                                            .offset(kl as isize))
                                                                            .offset(m as isize))
                                                                            .offset(n as isize)
                                                                            - *(*(*(*(*CGlobals::H_EGAC
                                                                                .offset(
                                                                                    spin as isize,
                                                                                ))
                                                                            .offset(ih as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(m as isize))
                                                                            .offset(n as isize);
                                                                        (*(*CGlobals::fGD_EGAC.offset(
                                                                            job_id as isize,
                                                                        ))
                                                                        .offset(
                                                                            (dim_matD * (Bnum + n)
                                                                                + (Anum + m))
                                                                                as isize,
                                                                        ))
                                                                        .i = alpha.i
                                                                            * *(*(*(*CGlobals::OLP_EGAC
                                                                                .offset(
                                                                                    ih as isize,
                                                                                ))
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
                                        } else {
                                            'port_c_scope_15757: {
                                                'port_c_scope_15758: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < ian {
                                                        'port_c_scope_15762: {
                                                            'port_c_scope_15763: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < jan {
                                                                    'port_c_scope_15767: {
                                                                        (*(*CGlobals::fGD_EGAC
                                                                            .offset(
                                                                                job_id as isize,
                                                                            ))
                                                                        .offset(
                                                                            (dim_matD * (Bnum + n)
                                                                                + (Anum + m))
                                                                                as isize,
                                                                        ))
                                                                        .r = 0.0f64;
                                                                        (*(*CGlobals::fGD_EGAC
                                                                            .offset(
                                                                                job_id as isize,
                                                                            ))
                                                                        .offset(
                                                                            (dim_matD * (Bnum + n)
                                                                                + (Anum + m))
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
                'port_c_scope_15104: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim_matD {
                        'port_c_scope_15590: {
                            'port_c_scope_15591: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim_matD {
                                    'port_c_scope_15595: {
                                        (*(*CGlobals::fGD_EGAC.offset(job_id as isize))
                                            .offset((dim_matD * j + i) as isize))
                                        .r = (*(*CGlobals::fGD_EGAC.offset(job_id as isize))
                                            .offset((dim_matD * j + i) as isize))
                                        .r - (*(*(*CGlobals::Sigma_EGAC
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(job_id as isize))
                                        .offset((dim_matD * j + i) as isize))
                                        .r;
                                        (*(*CGlobals::fGD_EGAC.offset(job_id as isize))
                                            .offset((dim_matD * j + i) as isize))
                                        .i = (*(*CGlobals::fGD_EGAC.offset(job_id as isize))
                                            .offset((dim_matD * j + i) as isize))
                                        .i - (*(*(*CGlobals::Sigma_EGAC
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(job_id as isize))
                                        .offset((dim_matD * j + i) as isize))
                                        .i;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Lapack_LU_Zinverse(dim_matD, *CGlobals::fGD_EGAC.offset(job_id as isize));
                Mc_AN = *CGlobals::G2M_DM_Snd_EGAC.offset(Gc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                'port_c_scope_15109: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_15387: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                            Bnum = *MP.offset(h_AN as isize);
                            'port_c_scope_15392: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_15396: {
                                        'port_c_scope_15397: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno2 {
                                                'port_c_scope_15401: {
                                                    *(*(*(*(*CGlobals::DM_Snd_EGAC
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) += (*(*CGlobals::fGD_EGAC
                                                        .offset(job_id as isize))
                                                    .offset((dim_matD * (Bnum + j) + i) as isize))
                                                    .r * weight.r
                                                        - (*(*CGlobals::fGD_EGAC
                                                            .offset(job_id as isize))
                                                        .offset(
                                                            (dim_matD * (Bnum + j) + i) as isize,
                                                        ))
                                                        .i * weight.i;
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
                'port_c_scope_15110: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_15114: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                            Bnum = *MP.offset(h_AN as isize);
                            'port_c_scope_15119: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno1 {
                                    'port_c_scope_15123: {
                                        'port_c_scope_15124: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno2 {
                                                'port_c_scope_15128: {
                                                    *(*(*(*CGlobals::GD_EGAC
                                                        .offset(job_id as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize) = *(*CGlobals::fGD_EGAC
                                                        .offset(job_id as isize))
                                                    .offset((dim_matD * (Bnum + j) + i) as isize);
                                                    sprintf(
                                                        &raw mut nanchar
                                                            as *mut ::core::ffi::c_char,
                                                        b"%8.4f\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        (*(*(*(*CGlobals::GD_EGAC
                                                            .offset(job_id as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize))
                                                        .r,
                                                    );
                                                    if !strstr(
                                                        &raw mut nanchar
                                                            as *mut ::core::ffi::c_char,
                                                        b"nan\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    )
                                                    .is_null()
                                                        || !strstr(
                                                            &raw mut nanchar
                                                                as *mut ::core::ffi::c_char,
                                                            b"NaN\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        )
                                                        .is_null()
                                                        || !strstr(
                                                            &raw mut nanchar
                                                                as *mut ::core::ffi::c_char,
                                                            b"inf\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        )
                                                        .is_null()
                                                        || !strstr(
                                                            &raw mut nanchar
                                                                as *mut ::core::ffi::c_char,
                                                            b"Inf\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        )
                                                        .is_null()
                                                    {
                                                        'port_c_scope_15133: {
                                                            printf(
                                                                b"ABC1 myid=%2d job_id=%2d job_gid=%2d Gc_AN=%2d i=%2d j=%2d alpha=%15.12f %15.12f\n\0"
                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                myid,
                                                                job_id,
                                                                job_gid,
                                                                Gc_AN,
                                                                i,
                                                                j,
                                                                alpha.r,
                                                                alpha.i,
                                                            );
                                                            fflush(CGlobals::stdout);
                                                            MPI_Finalize();
                                                            exit(0 as ::core::ffi::c_int);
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
            job_id += 1;
        }
    };
}
unsafe extern "C" fn Calc_Number_of_Electrons() -> ::core::ffi::c_double {
    let mut spin: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Mc_AN_OLP: ::core::ffi::c_int = 0;
    let mut my_N: ::core::ffi::c_double = 0.;
    let mut N: ::core::ffi::c_double = 0.;
    my_N = 0.0f64;
    'port_c_scope_14777: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_14825: {
                'port_c_scope_14826: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN < CGlobals::Matomnum_DM_Snd_EGAC {
                        'port_c_scope_14830: {
                            Gc_AN = *CGlobals::M2G_DM_Snd_EGAC.offset(Mc_AN as isize);
                            Mc_AN_OLP = *CGlobals::G2M_EGAC.offset(Gc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                            'port_c_scope_14835: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_14839: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                        'port_c_scope_14843: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno1 {
                                                'port_c_scope_14847: {
                                                    'port_c_scope_14848: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno2 {
                                                            'port_c_scope_14852: {
                                                                my_N += *(*(*(*(*CGlobals::DM_Snd_EGAC
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize)
                                                                    * *(*(*(*CGlobals::OLP_EGAC.offset(
                                                                        Mc_AN_OLP as isize,
                                                                    ))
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
            spin += 1;
        }
    }
    MPI_Allreduce(
        &raw mut my_N as *const ::core::ffi::c_void,
        &raw mut N as *mut ::core::ffi::c_void,
        1 as ::core::ffi::c_int,
        &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void as MPI_Datatype,
        &raw mut CGlobals::ompi_mpi_op_sum as *mut ::core::ffi::c_void as MPI_Op,
        CGlobals::mpi_comm_level1,
    );
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        N *= 2.0f64;
    }
    return N;
}
unsafe extern "C" fn Mixing_Sigma(
    mut myid: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut job_id: ::core::ffi::c_int,
    mut method: ::core::ffi::c_int,
    mut alphai: ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut dim_matD: ::core::ffi::c_int = 0;
    let mut coe0: ::core::ffi::c_double = 0.;
    let mut coe1: ::core::ffi::c_double = 0.;
    let mut cutval: ::core::ffi::c_double = 0.;
    coe0 = 1.0f64;
    coe1 = 1.0f64 - coe0;
    dim_matD = *CGlobals::dim_GD_EGAC.offset(job_id as isize);
    'port_c_scope_16270: {
        i = 0 as ::core::ffi::c_int;
        while i < dim_matD * dim_matD {
            'port_c_scope_16274: {
                (*(*(*CGlobals::Sigma_EGAC.offset(0 as ::core::ffi::c_int as isize))
                    .offset(job_id as isize))
                .offset(i as isize))
                .r =
                    coe0 * (*(*(*CGlobals::Sigma_EGAC.offset(0 as ::core::ffi::c_int as isize))
                        .offset(job_id as isize))
                    .offset(i as isize))
                    .r + coe1
                        * (*(*(*CGlobals::Sigma_EGAC.offset(1 as ::core::ffi::c_int as isize))
                            .offset(job_id as isize))
                        .offset(i as isize))
                        .r;
                (*(*(*CGlobals::Sigma_EGAC.offset(0 as ::core::ffi::c_int as isize))
                    .offset(job_id as isize))
                .offset(i as isize))
                .i =
                    coe0 * (*(*(*CGlobals::Sigma_EGAC.offset(0 as ::core::ffi::c_int as isize))
                        .offset(job_id as isize))
                    .offset(i as isize))
                    .i + coe1
                        * (*(*(*CGlobals::Sigma_EGAC.offset(1 as ::core::ffi::c_int as isize))
                            .offset(job_id as isize))
                        .offset(i as isize))
                        .i;
            }
            i += 1;
        }
    };
}
unsafe extern "C" fn Find_Trial_ChemP_by_Muller(
    mut SCF_iter: ::core::ffi::c_int,
    mut num_loop: ::core::ffi::c_int,
    mut pTrial_ChemP: *mut ::core::ffi::c_double,
    mut pDiff_Num: *mut ::core::ffi::c_double,
    mut DeltaMu: *mut ::core::ffi::c_double,
    mut DeltaN: *mut ::core::ffi::c_double,
    mut DeltaNp: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut stepw: ::core::ffi::c_double = 0.;
    let mut y31: ::core::ffi::c_double = 0.;
    let mut x0: ::core::ffi::c_double = 0.;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut x3: ::core::ffi::c_double = 0.;
    let mut y0: ::core::ffi::c_double = 0.;
    let mut y1: ::core::ffi::c_double = 0.;
    let mut y2: ::core::ffi::c_double = 0.;
    let mut y3: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut i0: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut num4: ::core::ffi::c_int = 0;
    let mut po3: ::core::ffi::c_int = 0;
    let mut po4: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_double = 0.;
    let mut b: ::core::ffi::c_double = 0.;
    let mut c: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut g0: ::core::ffi::c_double = 0.;
    let mut g1: ::core::ffi::c_double = 0.;
    let mut g2: ::core::ffi::c_double = 0.;
    let mut dFa: ::core::ffi::c_double = 0.;
    let mut dFb: ::core::ffi::c_double = 0.;
    let mut dFc: ::core::ffi::c_double = 0.;
    let mut dF: ::core::ffi::c_double = 0.;
    let mut dF0: ::core::ffi::c_double = 0.;
    let mut F: ::core::ffi::c_double = 0.;
    let mut xx: [::core::ffi::c_double; 5] = [0.; 5];
    let mut yy: [::core::ffi::c_double; 5] = [0.; 5];
    let mut zz: [::core::ffi::c_double; 5] = [0.; 5];
    let mut yy0: [::core::ffi::c_double; 5] = [0.; 5];
    let mut z0: ::core::ffi::c_double = 0.;
    let mut z1: ::core::ffi::c_double = 0.;
    let mut z2: ::core::ffi::c_double = 0.;
    let mut a1: ::core::ffi::c_double = 0.;
    let mut a2: ::core::ffi::c_double = 0.;
    let mut a3: ::core::ffi::c_double = 0.;
    let mut det: ::core::ffi::c_double = 0.;
    let mut a11: ::core::ffi::c_double = 0.;
    let mut a12: ::core::ffi::c_double = 0.;
    let mut a13: ::core::ffi::c_double = 0.;
    let mut a21: ::core::ffi::c_double = 0.;
    let mut a22: ::core::ffi::c_double = 0.;
    let mut a23: ::core::ffi::c_double = 0.;
    let mut a31: ::core::ffi::c_double = 0.;
    let mut a32: ::core::ffi::c_double = 0.;
    let mut a33: ::core::ffi::c_double = 0.;
    let mut scaling4: ::core::ffi::c_double = 0.;
    let mut Trial_ChemP: ::core::ffi::c_double = 0.;
    let mut Trial_ChemP0: ::core::ffi::c_double = 0.;
    let mut flag_nan: ::core::ffi::c_int = 0;
    let mut nanchar: [::core::ffi::c_char; 300] = [0; 300];
    Trial_ChemP = *pTrial_ChemP.offset(3 as ::core::ffi::c_int as isize);
    x0 = *pTrial_ChemP.offset(0 as ::core::ffi::c_int as isize);
    x1 = *pTrial_ChemP.offset(1 as ::core::ffi::c_int as isize);
    x2 = *pTrial_ChemP.offset(2 as ::core::ffi::c_int as isize);
    x3 = *pTrial_ChemP.offset(3 as ::core::ffi::c_int as isize);
    y0 = *pDiff_Num.offset(0 as ::core::ffi::c_int as isize);
    y1 = *pDiff_Num.offset(1 as ::core::ffi::c_int as isize);
    y2 = *pDiff_Num.offset(2 as ::core::ffi::c_int as isize);
    y3 = *pDiff_Num.offset(3 as ::core::ffi::c_int as isize);
    y31 = *pDiff_Num.offset(4 as ::core::ffi::c_int as isize);
    if num_loop == 2 as ::core::ffi::c_int {
        'port_c_scope_14488: {
            *DeltaMu.offset(2 as ::core::ffi::c_int as isize) =
                *DeltaMu.offset(1 as ::core::ffi::c_int as isize);
            *DeltaN.offset(2 as ::core::ffi::c_int as isize) =
                *DeltaN.offset(1 as ::core::ffi::c_int as isize);
            *DeltaNp.offset(2 as ::core::ffi::c_int as isize) =
                *DeltaNp.offset(1 as ::core::ffi::c_int as isize);
            *DeltaMu.offset(1 as ::core::ffi::c_int as isize) =
                *DeltaMu.offset(0 as ::core::ffi::c_int as isize);
            *DeltaN.offset(1 as ::core::ffi::c_int as isize) =
                *DeltaN.offset(0 as ::core::ffi::c_int as isize);
            *DeltaNp.offset(1 as ::core::ffi::c_int as isize) =
                *DeltaNp.offset(0 as ::core::ffi::c_int as isize);
            *DeltaMu.offset(0 as ::core::ffi::c_int as isize) =
                *DeltaMu.offset(6 as ::core::ffi::c_int as isize);
            *DeltaN.offset(0 as ::core::ffi::c_int as isize) = y31;
            *DeltaNp.offset(0 as ::core::ffi::c_int as isize) = y3;
        }
    }
    if num_loop == 1 as ::core::ffi::c_int {
        'port_c_scope_11565: {
            y31 = y3;
            if SCF_iter < 4 as ::core::ffi::c_int {
                'port_c_scope_13932: {
                    stepw = fabs(y3);
                    if 0.02f64 < stepw {
                        stepw = -sgn(y3) * 0.02f64;
                    } else {
                        stepw = -(y3 + 10.0f64 * y3 * y3);
                    }
                    Trial_ChemP = Trial_ChemP + stepw;
                }
            } else {
                'port_c_scope_13933: {
                    z0 = *DeltaNp.offset(0 as ::core::ffi::c_int as isize);
                    z1 = *DeltaNp.offset(1 as ::core::ffi::c_int as isize);
                    z2 = *DeltaNp.offset(2 as ::core::ffi::c_int as isize);
                    a11 = *DeltaN.offset(0 as ::core::ffi::c_int as isize);
                    a12 = *DeltaMu.offset(0 as ::core::ffi::c_int as isize);
                    a13 = *DeltaN.offset(0 as ::core::ffi::c_int as isize)
                        * *DeltaMu.offset(0 as ::core::ffi::c_int as isize);
                    a21 = *DeltaN.offset(1 as ::core::ffi::c_int as isize);
                    a22 = *DeltaMu.offset(1 as ::core::ffi::c_int as isize);
                    a23 = *DeltaN.offset(1 as ::core::ffi::c_int as isize)
                        * *DeltaMu.offset(1 as ::core::ffi::c_int as isize);
                    a31 = *DeltaN.offset(2 as ::core::ffi::c_int as isize);
                    a32 = *DeltaMu.offset(2 as ::core::ffi::c_int as isize);
                    a33 = *DeltaN.offset(2 as ::core::ffi::c_int as isize)
                        * *DeltaMu.offset(2 as ::core::ffi::c_int as isize);
                    det = a11 * a22 * a33 + a21 * a32 * a13 + a31 * a12 * a23
                        - a11 * a32 * a23
                        - a31 * a22 * a13
                        - a21 * a12 * a33;
                    a1 = ((a22 * a33 - a23 * a32) * z0
                        + (a13 * a32 - a12 * a33) * z1
                        + (a12 * a23 - a13 * a22) * z2)
                        / det;
                    a2 = ((a23 * a31 - a21 * a33) * z0
                        + (a11 * a33 - a13 * a31) * z1
                        + (a13 * a21 - a11 * a23) * z2)
                        / det;
                    a3 = ((a21 * a32 - a22 * a31) * z0
                        + (a12 * a31 - a11 * a32) * z1
                        + (a11 * a22 - a12 * a21) * z2)
                        / det;
                    stepw = -a1 * y3 / (a2 + a3 * y3);
                    flag_nan = 0 as ::core::ffi::c_int;
                    sprintf(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                        stepw,
                    );
                    if !strstr(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"nan\0" as *const u8 as *const ::core::ffi::c_char,
                    )
                    .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                    {
                        'port_c_scope_13955: {
                            flag_nan = 1 as ::core::ffi::c_int;
                            stepw = fabs(y3);
                            if 0.02f64 < stepw {
                                stepw = -sgn(y3) * 0.02f64;
                            } else {
                                stepw = -(y3 + y3 * y3);
                            }
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    } else {
                        'port_c_scope_13956: {
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    }
                }
            }
            x0 = x3;
            y0 = y3;
        }
    } else if num_loop == 2 as ::core::ffi::c_int {
        'port_c_scope_11568: {
            x1 = x3;
            y1 = y3;
            Trial_ChemP0 = (x1 * y0 - x0 * y1) / (y0 - y1);
            if 0.1f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                'port_c_scope_13855: {
                    Trial_ChemP = Trial_ChemP + 0.1f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                }
            } else {
                'port_c_scope_13856: {
                    Trial_ChemP = Trial_ChemP0;
                }
            }
        }
    } else if num_loop == 3 as ::core::ffi::c_int {
        'port_c_scope_11571: {
            x2 = x3;
            y2 = y3;
            a = y0 / (x0 - x2) / (x0 - x1) - y1 / (x1 - x2) / (x0 - x1)
                + y2 / (x0 - x2) / (x1 - x2);
            b = -(x2 + x1) * y0 / (x0 - x2) / (x0 - x1) + (x0 + x2) * y1 / (x1 - x2) / (x0 - x1)
                - (x1 + x0) * y2 / (x0 - x2) / (x1 - x2);
            c = x1 * x2 * y0 / (x0 - x2) / (x0 - x1) - x2 * x0 * y1 / (x1 - x2) / (x0 - x1)
                + x0 * x1 * y2 / (x0 - x2) / (x1 - x2);
            po4 = 0 as ::core::ffi::c_int;
            num4 = 0 as ::core::ffi::c_int;
            scaling4 = 0.3f64;
            dF = 1000.0f64;
            loop {
                'port_c_scope_13386: {
                    g0 = a * x0 * x0 + b * x0 + c - y0;
                    g1 = a * x1 * x1 + b * x1 + c - y1;
                    g2 = a * x2 * x2 + b * x2 + c - y2;
                    dFa = 2.0f64 * (g0 * x0 * x0 + g1 * x1 * x1 + g2 * x2 * x2);
                    dFb = 2.0f64 * (g0 * x0 + g1 * x1 + g2 * x2);
                    dFc = 2.0f64 * (g0 + g1 + g2);
                    F = g0 * g0 + g1 * g1 + g2 * g2;
                    dF0 = dF;
                    dF = sqrt(fabs(dFa * dFa + dFb * dFb + dFc * dFc));
                    if dF0 < dF {
                        scaling4 /= 1.5f64;
                    }
                    a -= scaling4 * dFa;
                    b -= scaling4 * dFb;
                    c -= scaling4 * dFc;
                    if dF < 1.0e-11f64 {
                        po4 = 1 as ::core::ffi::c_int;
                    }
                    num4 += 1;
                }
                if !(po4 == 0 as ::core::ffi::c_int && num4 < 100 as ::core::ffi::c_int) {
                    break;
                }
            }
            if 0.0f64 <= b {
                Trial_ChemP0 = -2.0f64 * c
                    / (b + sqrt(fabs(
                        b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                    )));
            } else {
                Trial_ChemP0 =
                    (-b + sqrt(fabs(
                        b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                    ))) / (2.0f64 * a);
            }
            flag_nan = 0 as ::core::ffi::c_int;
            sprintf(
                &raw mut nanchar as *mut ::core::ffi::c_char,
                b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                Trial_ChemP0,
            );
            if !strstr(
                &raw mut nanchar as *mut ::core::ffi::c_char,
                b"nan\0" as *const u8 as *const ::core::ffi::c_char,
            )
            .is_null()
                || !strstr(
                    &raw mut nanchar as *mut ::core::ffi::c_char,
                    b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
                || !strstr(
                    &raw mut nanchar as *mut ::core::ffi::c_char,
                    b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
                || !strstr(
                    &raw mut nanchar as *mut ::core::ffi::c_char,
                    b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
                )
                .is_null()
            {
                'port_c_scope_13164: {
                    flag_nan = 1 as ::core::ffi::c_int;
                    stepw = fabs(y3);
                    if 0.02f64 < stepw {
                        stepw = -sgn(y3) * 0.02f64;
                    } else {
                        stepw = -(y3 + y3 * y3);
                    }
                    Trial_ChemP = Trial_ChemP + stepw;
                }
            } else {
                'port_c_scope_13165: {
                    if 0.02f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                        'port_c_scope_13168: {
                            Trial_ChemP = Trial_ChemP + 0.02f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                        }
                    } else {
                        'port_c_scope_13169: {
                            Trial_ChemP = Trial_ChemP0;
                        }
                    }
                }
            }
        }
    } else {
        'port_c_scope_11572: {
            Trial_ChemP0 = Trial_ChemP;
            xx[1 as ::core::ffi::c_int as usize] = x0;
            xx[2 as ::core::ffi::c_int as usize] = x1;
            xx[3 as ::core::ffi::c_int as usize] = x2;
            xx[4 as ::core::ffi::c_int as usize] = x3;
            yy[1 as ::core::ffi::c_int as usize] = y0;
            yy[2 as ::core::ffi::c_int as usize] = y1;
            yy[3 as ::core::ffi::c_int as usize] = y2;
            yy[4 as ::core::ffi::c_int as usize] = y3;
            qsort_double(
                4 as ::core::ffi::c_long,
                &raw mut xx as *mut ::core::ffi::c_double,
                &raw mut yy as *mut ::core::ffi::c_double,
            );
            po3 = 0 as ::core::ffi::c_int;
            'port_c_scope_11584: {
                i = 1 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_13040: {
                        if yy[i as usize] * yy[(i + 1 as ::core::ffi::c_int) as usize] < 0.0f64 {
                            'port_c_scope_13043: {
                                i0 = i;
                                po3 = 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if po3 == 1 as ::core::ffi::c_int {
                'port_c_scope_11587: {
                    if i0 == 1 as ::core::ffi::c_int {
                        'port_c_scope_12727: {
                            x0 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                            x1 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                            x2 = xx[(i0 + 2 as ::core::ffi::c_int) as usize];
                            y0 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                            y1 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                            y2 = yy[(i0 + 2 as ::core::ffi::c_int) as usize];
                        }
                    } else if i0 == 2 as ::core::ffi::c_int {
                        'port_c_scope_12730: {
                            if fabs(yy[(i0 - 1 as ::core::ffi::c_int) as usize])
                                < fabs(yy[(i0 + 2 as ::core::ffi::c_int) as usize])
                            {
                                'port_c_scope_12805: {
                                    x0 = xx[(i0 - 1 as ::core::ffi::c_int) as usize];
                                    x1 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    x2 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                                    y0 = yy[(i0 - 1 as ::core::ffi::c_int) as usize];
                                    y1 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    y2 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                                }
                            } else {
                                'port_c_scope_12806: {
                                    x0 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    x1 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                                    x2 = xx[(i0 + 2 as ::core::ffi::c_int) as usize];
                                    y0 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                                    y1 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                                    y2 = yy[(i0 + 2 as ::core::ffi::c_int) as usize];
                                }
                            }
                        }
                    } else if i0 == 3 as ::core::ffi::c_int {
                        'port_c_scope_12733: {
                            x0 = xx[(i0 - 1 as ::core::ffi::c_int) as usize];
                            x1 = xx[(i0 + 0 as ::core::ffi::c_int) as usize];
                            x2 = xx[(i0 + 1 as ::core::ffi::c_int) as usize];
                            y0 = yy[(i0 - 1 as ::core::ffi::c_int) as usize];
                            y1 = yy[(i0 + 0 as ::core::ffi::c_int) as usize];
                            y2 = yy[(i0 + 1 as ::core::ffi::c_int) as usize];
                        }
                    }
                    a = y0 / (x0 - x2) / (x0 - x1) - y1 / (x1 - x2) / (x0 - x1)
                        + y2 / (x0 - x2) / (x1 - x2);
                    b = -(x2 + x1) * y0 / (x0 - x2) / (x0 - x1)
                        + (x0 + x2) * y1 / (x1 - x2) / (x0 - x1)
                        - (x1 + x0) * y2 / (x0 - x2) / (x1 - x2);
                    c = x1 * x2 * y0 / (x0 - x2) / (x0 - x1) - x2 * x0 * y1 / (x1 - x2) / (x0 - x1)
                        + x0 * x1 * y2 / (x0 - x2) / (x1 - x2);
                    po4 = 0 as ::core::ffi::c_int;
                    num4 = 0 as ::core::ffi::c_int;
                    scaling4 = 0.3f64;
                    dF = 1000.0f64;
                    loop {
                        'port_c_scope_12261: {
                            g0 = a * x0 * x0 + b * x0 + c - y0;
                            g1 = a * x1 * x1 + b * x1 + c - y1;
                            g2 = a * x2 * x2 + b * x2 + c - y2;
                            dFa = 2.0f64 * (g0 * x0 * x0 + g1 * x1 * x1 + g2 * x2 * x2);
                            dFb = 2.0f64 * (g0 * x0 + g1 * x1 + g2 * x2);
                            dFc = 2.0f64 * (g0 + g1 + g2);
                            F = g0 * g0 + g1 * g1 + g2 * g2;
                            dF0 = dF;
                            dF = sqrt(fabs(dFa * dFa + dFb * dFb + dFc * dFc));
                            if dF0 < dF {
                                scaling4 /= 1.5f64;
                            }
                            a -= scaling4 * dFa;
                            b -= scaling4 * dFb;
                            c -= scaling4 * dFc;
                            if dF < 1.0e-11f64 {
                                po4 = 1 as ::core::ffi::c_int;
                            }
                            num4 += 1;
                        }
                        if !(po4 == 0 as ::core::ffi::c_int && num4 < 100 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    if 0.0f64 <= b {
                        Trial_ChemP0 = -2.0f64 * c
                            / (b + sqrt(fabs(
                                b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                            )));
                    } else {
                        Trial_ChemP0 =
                            (-b + sqrt(fabs(
                                b * b - 4 as ::core::ffi::c_int as ::core::ffi::c_double * a * c,
                            ))) / (2.0f64 * a);
                    }
                    flag_nan = 0 as ::core::ffi::c_int;
                    sprintf(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                        Trial_ChemP0,
                    );
                    if !strstr(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"nan\0" as *const u8 as *const ::core::ffi::c_char,
                    )
                    .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                    {
                        'port_c_scope_12036: {
                            flag_nan = 1 as ::core::ffi::c_int;
                            stepw = fabs(y3);
                            if 0.02f64 < stepw {
                                stepw = -sgn(y3) * 0.02f64;
                            } else {
                                stepw = -(y3 + y3 * y3);
                            }
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    } else {
                        'port_c_scope_12037: {
                            if 0.02f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                                'port_c_scope_12040: {
                                    Trial_ChemP =
                                        Trial_ChemP + 0.02f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                                }
                            } else {
                                'port_c_scope_12041: {
                                    Trial_ChemP = Trial_ChemP0;
                                }
                            }
                        }
                    }
                }
            } else {
                'port_c_scope_11588: {
                    yy[1 as ::core::ffi::c_int as usize] = fabs(y0);
                    yy[2 as ::core::ffi::c_int as usize] = fabs(y1);
                    yy[3 as ::core::ffi::c_int as usize] = fabs(y2);
                    yy[4 as ::core::ffi::c_int as usize] = fabs(y3);
                    zz[1 as ::core::ffi::c_int as usize] =
                        1 as ::core::ffi::c_int as ::core::ffi::c_double;
                    zz[2 as ::core::ffi::c_int as usize] =
                        2 as ::core::ffi::c_int as ::core::ffi::c_double;
                    zz[3 as ::core::ffi::c_int as usize] =
                        3 as ::core::ffi::c_int as ::core::ffi::c_double;
                    zz[4 as ::core::ffi::c_int as usize] =
                        4 as ::core::ffi::c_int as ::core::ffi::c_double;
                    xx[1 as ::core::ffi::c_int as usize] = x0;
                    xx[2 as ::core::ffi::c_int as usize] = x1;
                    xx[3 as ::core::ffi::c_int as usize] = x2;
                    xx[4 as ::core::ffi::c_int as usize] = x3;
                    yy0[1 as ::core::ffi::c_int as usize] = y0;
                    yy0[2 as ::core::ffi::c_int as usize] = y1;
                    yy0[3 as ::core::ffi::c_int as usize] = y2;
                    yy0[4 as ::core::ffi::c_int as usize] = y3;
                    qsort_double(
                        4 as ::core::ffi::c_long,
                        &raw mut yy as *mut ::core::ffi::c_double,
                        &raw mut zz as *mut ::core::ffi::c_double,
                    );
                    i0 = zz[1 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
                    i1 = zz[2 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
                    i2 = zz[3 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
                    x0 = xx[i0 as usize];
                    x1 = xx[i1 as usize];
                    x2 = xx[i2 as usize];
                    y0 = yy0[i0 as usize];
                    y1 = yy0[i1 as usize];
                    y2 = yy0[i2 as usize];
                    Trial_ChemP0 = (x1 * y0 - x0 * y1) / (y0 - y1);
                    flag_nan = 0 as ::core::ffi::c_int;
                    sprintf(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"%8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                        Trial_ChemP0,
                    );
                    if !strstr(
                        &raw mut nanchar as *mut ::core::ffi::c_char,
                        b"nan\0" as *const u8 as *const ::core::ffi::c_char,
                    )
                    .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"NaN\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"inf\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                        || !strstr(
                            &raw mut nanchar as *mut ::core::ffi::c_char,
                            b"Inf\0" as *const u8 as *const ::core::ffi::c_char,
                        )
                        .is_null()
                    {
                        'port_c_scope_11620: {
                            flag_nan = 1 as ::core::ffi::c_int;
                            stepw = fabs(y3);
                            if 0.02f64 < stepw {
                                stepw = -sgn(y3) * 0.02f64;
                            } else {
                                stepw = -(y3 + y3 * y3);
                            }
                            Trial_ChemP = Trial_ChemP + stepw;
                        }
                    } else {
                        'port_c_scope_11621: {
                            if 0.02f64 < fabs(Trial_ChemP - Trial_ChemP0) {
                                'port_c_scope_11624: {
                                    Trial_ChemP =
                                        Trial_ChemP + 0.02f64 * sgn(Trial_ChemP0 - Trial_ChemP);
                                }
                            } else {
                                'port_c_scope_11625: {
                                    Trial_ChemP = Trial_ChemP0;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    *pTrial_ChemP.offset(0 as ::core::ffi::c_int as isize) = x0;
    *pTrial_ChemP.offset(1 as ::core::ffi::c_int as isize) = x1;
    *pTrial_ChemP.offset(2 as ::core::ffi::c_int as isize) = x2;
    *pTrial_ChemP.offset(3 as ::core::ffi::c_int as isize) = x3;
    *pDiff_Num.offset(0 as ::core::ffi::c_int as isize) = y0;
    *pDiff_Num.offset(1 as ::core::ffi::c_int as isize) = y1;
    *pDiff_Num.offset(2 as ::core::ffi::c_int as isize) = y2;
    *pDiff_Num.offset(3 as ::core::ffi::c_int as isize) = y3;
    *pDiff_Num.offset(4 as ::core::ffi::c_int as isize) = y31;
    *DeltaMu.offset(6 as ::core::ffi::c_int as isize) = stepw;
    return Trial_ChemP;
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
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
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
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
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
        pub(super) static mut Uxc: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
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
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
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
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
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
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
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
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut PreNum: ::core::ffi::c_int;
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
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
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
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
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
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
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
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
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
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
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
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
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
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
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
