// Original source: source/Band_DFT_MO.c.
// /**********************************************************************
//   Band_DFT_MO.c:
//
//      Band_DFT_MO.c is a subroutine to calculate wave functions
//      at given k-points for the file output.
//
//   Log of Band_DFT_MO.c:
//
//      15/May/2003  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn Get_OneD_HS_Col(
        set_flag: ::core::ffi::c_int,
        RH: *mut *mut *mut *mut ::core::ffi::c_double,
        H1: *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
        order_GA: *mut ::core::ffi::c_int,
        My_NZeros: *mut ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        is2: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn Eigen_PHH(
        MPI_Current_Comm_WD: MPI_Comm,
        ac: *mut *mut dcomplex,
        ko: *mut ::core::ffi::c_double,
        n: ::core::ffi::c_int,
        EVmax: ::core::ffi::c_int,
        bcast_flag: ::core::ffi::c_int,
    );
    fn BroadCast_ComplexMatrix(
        MPI_Current_Comm_WD: MPI_Comm,
        Mat: *mut *mut dcomplex,
        n: ::core::ffi::c_int,
        is1: *mut ::core::ffi::c_int,
        ie1: *mut ::core::ffi::c_int,
        myid: ::core::ffi::c_int,
        numprocs: ::core::ffi::c_int,
        stat_send: *mut MPI_Status,
        request_send: *mut MPI_Request,
        request_recv: *mut MPI_Request,
    );
    fn fnjoint(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
    );
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_dtime"]
    fn dtime(_: *mut ::core::ffi::c_double);
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Band_DFT_MO(
    mut nkpoint: ::core::ffi::c_int,
    mut kpoint: *mut *mut ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    if SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_11351: {
            Band_DFT_MO_Col(nkpoint, kpoint, SpinP_switch, nh, CntOLP);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_11354: {
            Band_DFT_MO_NonCol(nkpoint, kpoint, SpinP_switch, nh, ImNL, CntOLP);
        }
    }
}
unsafe extern "C" fn Band_DFT_MO_Col(
    mut nkpoint: ::core::ffi::c_int,
    mut kpoint: *mut *mut ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut RnB: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut nhomos: ::core::ffi::c_int = 0;
    let mut nlumos: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut snum_i: ::core::ffi::c_double = 0.;
    let mut snum_j: ::core::ffi::c_double = 0.;
    let mut snum_k: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut AcP: ::core::ffi::c_double = 0.;
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut ko: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EIGEN: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut koS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut S1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u2: ::core::ffi::c_double = 0.;
    let mut v2: ::core::ffi::c_double = 0.;
    let mut uv: ::core::ffi::c_double = 0.;
    let mut vu: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut Resum: ::core::ffi::c_double = 0.;
    let mut ResumE: ::core::ffi::c_double = 0.;
    let mut Redum: ::core::ffi::c_double = 0.;
    let mut Redum2: ::core::ffi::c_double = 0.;
    let mut Imdum: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-14f64;
    let mut x_cut: ::core::ffi::c_double = 30.0f64;
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize] = [[::core::ptr::null_mut::<::core::ffi::c_char>();
        (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut operate: [::core::ffi::c_char; 300] = [0; 300];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        printf(b"\nBand_DFT_MO start\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    fflush(CGlobals::stdout);
    dtime(&raw mut TStime);
    if myid == Host_ID {
        'port_c_scope_24463: {
            sprintf(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"%s%s.coes\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut operate as *mut ::core::ffi::c_char,
                b"ab\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp1 != NULL.cast() {
                'port_c_scope_24468: {
                    remove(&raw mut operate as *mut ::core::ffi::c_char);
                    fclose(fp1);
                    fp1 = fopen(
                        &raw mut operate as *mut ::core::ffi::c_char,
                        b"ab\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                }
            }
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    order_GA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_18500: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_24365: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    ko = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_18502: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_24317: {
                let fresh4 = &raw mut *ko.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    koS = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    EIGEN = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_18505: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
            'port_c_scope_24216: {
                let fresh5 = &raw mut *EIGEN.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_24218: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
                        'port_c_scope_24222: {
                            let fresh6 = &raw mut *(*EIGEN.offset(i as isize)).offset(j as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    H = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_18507: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_24130: {
                let fresh7 = &raw mut *H.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_24132: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_24136: {
                            let fresh8 = &raw mut *(*H.offset(i as isize)).offset(j as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut dcomplex;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    S = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_18509: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_24083: {
                let fresh9 = &raw mut *S.offset(i as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    M1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_18512: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_23983: {
                let fresh10 = &raw mut *C.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_23985: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_23989: {
                            let fresh11 = &raw mut *(*C.offset(i as isize)).offset(j as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<dcomplex>() as size_t)
                                    .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                            ) as *mut dcomplex;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut ::core::ffi::c_double;
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    if numprocs <= n {
        'port_c_scope_23751: {
            av_num = n as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_23821: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_23843: {
                        *is1.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is1.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie1.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = n;
        }
    } else {
        'port_c_scope_23752: {
            'port_c_scope_23753: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_23789: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_23754: {
                ID = n;
                while ID < numprocs {
                    'port_c_scope_23758: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    size_H1 = Get_OneD_HS_Col(
        0 as ::core::ffi::c_int,
        CntOLP,
        &raw mut tmp,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    S1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    H1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_18523: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_23676: {
                let fresh12 = &raw mut *H1.offset(spin as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(size_H1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            spin += 1;
        }
    }
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        CntOLP,
        S1,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_23566: {
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *nh.offset(0 as ::core::ffi::c_int as isize),
                *H1.offset(0 as ::core::ffi::c_int as isize),
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
        }
    } else {
        'port_c_scope_23567: {
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *nh.offset(0 as ::core::ffi::c_int as isize),
                *H1.offset(0 as ::core::ffi::c_int as isize),
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *nh.offset(1 as ::core::ffi::c_int as isize),
                *H1.offset(1 as ::core::ffi::c_int as isize),
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
        }
    }
    dtime(&raw mut SiloopTime);
    'port_c_scope_18527: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < nkpoint {
            'port_c_scope_18968: {
                if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                    printf(
                        b"kpoint=%i /%i\n\0" as *const u8 as *const ::core::ffi::c_char,
                        kloop + 1 as ::core::ffi::c_int,
                        nkpoint,
                    );
                }
                k1 = *(*kpoint.offset(kloop as isize)).offset(1 as ::core::ffi::c_int as isize);
                k2 = *(*kpoint.offset(kloop as isize)).offset(2 as ::core::ffi::c_int as isize);
                k3 = *(*kpoint.offset(kloop as isize)).offset(3 as ::core::ffi::c_int as isize);
                'port_c_scope_18973: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_23459: {
                            'port_c_scope_23460: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_23464: {
                                        *(*S.offset(i1 as isize)).offset(j1 as isize) =
                                            Complex(0.0f64, 0.0f64);
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_18975: {
                    AN = 1 as ::core::ffi::c_int;
                    while AN <= CGlobals::atomnum {
                        'port_c_scope_23172: {
                            GA_AN = *order_GA.offset(AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_23177: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_23181: {
                                        GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                            .offset(LB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                        Bnum = *MP.offset(GB_AN as isize);
                                        l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                        l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                        l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                            .offset(3 as ::core::ffi::c_int as isize);
                                        kRn = k1 * l1 as ::core::ffi::c_double
                                            + k2 * l2 as ::core::ffi::c_double
                                            + k3 * l3 as ::core::ffi::c_double;
                                        si = sin(2.0f64 * PI * kRn);
                                        co = cos(2.0f64 * PI * kRn);
                                        'port_c_scope_23193: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_23197: {
                                                    'port_c_scope_23198: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_23202: {
                                                                (*(*S.offset(
                                                                    (Anum + i) as isize,
                                                                ))
                                                                .offset((Bnum + j) as isize))
                                                                .r += *S1.offset(k as isize) * co;
                                                                (*(*S.offset(
                                                                    (Anum + i) as isize,
                                                                ))
                                                                .offset((Bnum + j) as isize))
                                                                .i += *S1.offset(k as isize) * si;
                                                                k += 1;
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
                        AN += 1;
                    }
                }
                Eigen_PHH(
                    CGlobals::mpi_comm_level1,
                    S,
                    koS,
                    n,
                    n,
                    1 as ::core::ffi::c_int,
                );
                if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                    'port_c_scope_23110: {
                        printf(
                            b"  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            kloop,
                            k1,
                            k2,
                            k3,
                        );
                        'port_c_scope_23112: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_23116: {
                                    printf(
                                        b"  Eigenvalues of OLP  %2d  %15.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i1,
                                        *koS.offset(i1 as isize),
                                    );
                                }
                                i1 += 1;
                            }
                        }
                    }
                }
                'port_c_scope_18978: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_23083: {
                            if *koS.offset(l as isize) < 0.0f64 {
                                *koS.offset(l as isize) = 1.0e-14f64;
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_18979: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        *M1.offset(l as isize) = 1.0f64 / sqrt(*koS.offset(l as isize));
                        l += 1;
                    }
                }
                'port_c_scope_18980: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_22969: {
                            'port_c_scope_22970: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_22974: {
                                        (*(*S.offset(i1 as isize)).offset(j1 as isize)).r =
                                            (*(*S.offset(i1 as isize)).offset(j1 as isize)).r
                                                * *M1.offset(j1 as isize);
                                        (*(*S.offset(i1 as isize)).offset(j1 as isize)).i =
                                            (*(*S.offset(i1 as isize)).offset(j1 as isize)).i
                                                * *M1.offset(j1 as isize);
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_18981: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_20898: {
                            'port_c_scope_20899: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_22916: {
                                        'port_c_scope_22917: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_22921: {
                                                    *(*(*H.offset(spin as isize))
                                                        .offset(i1 as isize))
                                                    .offset(j1 as isize) = Complex(0.0f64, 0.0f64);
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            k = 0 as ::core::ffi::c_int;
                            'port_c_scope_20901: {
                                AN = 1 as ::core::ffi::c_int;
                                while AN <= CGlobals::atomnum {
                                    'port_c_scope_22599: {
                                        GA_AN = *order_GA.offset(AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_22604: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_22608: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                    Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                        .offset(LB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    tnoB = *CGlobals::Spe_Total_CNO
                                                        .offset(wanB as isize);
                                                    Bnum = *MP.offset(GB_AN as isize);
                                                    l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                    kRn = k1 * l1 as ::core::ffi::c_double
                                                        + k2 * l2 as ::core::ffi::c_double
                                                        + k3 * l3 as ::core::ffi::c_double;
                                                    si = sin(2.0f64 * PI * kRn);
                                                    co = cos(2.0f64 * PI * kRn);
                                                    'port_c_scope_22620: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_22624: {
                                                                'port_c_scope_22625: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_22629: {
                                                                            (*(*(*H.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(
                                                                                (Anum + i) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (Bnum + j) as isize,
                                                                            ))
                                                                            .r += *(*H1.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * co;
                                                                            (*(*(*H.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(
                                                                                (Anum + i) as isize,
                                                                            ))
                                                                            .offset(
                                                                                (Bnum + j) as isize,
                                                                            ))
                                                                            .i += *(*H1.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(k as isize)
                                                                                * si;
                                                                            k += 1;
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
                                    AN += 1;
                                }
                            }
                            'port_c_scope_20902: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_22519: {
                                        'port_c_scope_22520: {
                                            j1 = i1 + 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_22524: {
                                                    Ctmp1 = *(*S.offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    Ctmp2 = *(*S.offset(j1 as isize))
                                                        .offset(i1 as isize);
                                                    *(*S.offset(i1 as isize)).offset(j1 as isize) =
                                                        Ctmp2;
                                                    *(*S.offset(j1 as isize)).offset(i1 as isize) =
                                                        Ctmp1;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            crate::port_openmp::parallel(&|| {
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                crate::port_openmp::port_for_static(
                                    *is1.offset(myid as isize) as ::core::ffi::c_long,
                                    *ie1.offset(myid as isize) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_20903: {
                                        j1 = port_first as ::core::ffi::c_int;
                                        while (j1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_21950: {
                                                'port_c_scope_21951: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n - 1 as ::core::ffi::c_int {
                                                        'port_c_scope_22135: {
                                                            let mut sum0: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sum1: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi0: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi1: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_22138: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_22230: {
                                                                        sum0 += (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 0 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .r * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .r - (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 0 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .i;
                                                                        sum1 += (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .r * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .r - (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .i;
                                                                        sumi0 += (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 0 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .r * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .i + (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 0 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .r;
                                                                        sumi1 += (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .r * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .i + (*(*(*H
                                                                    .offset(spin as isize))
                                                                .offset(
                                                                    (i1 + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(l as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .r;
                                                                    }
                                                                    l += 1;
                                                                }
                                                            }
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(
                                                                (i1 + 0 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r = sum0;
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(
                                                                (i1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .r = sum1;
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(
                                                                (i1 + 0 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i = sumi0;
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(
                                                                (i1 + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .i = sumi1;
                                                        }
                                                        i1 += 2 as ::core::ffi::c_int;
                                                    }
                                                }
                                                'port_c_scope_21952: {
                                                    while i1 <= n {
                                                        'port_c_scope_21955: {
                                                            let mut sum: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_21958: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_22002: {
                                                                        sum += (*(*(*H.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .r * (*(*S
                                                                            .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .r - (*(*(*H
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .i * (*(*S
                                                                            .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .i;
                                                                        sumi += (*(*(*H.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .r * (*(*S
                                                                            .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .i + (*(*(*H
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .i * (*(*S
                                                                            .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .r;
                                                                    }
                                                                    l += 1;
                                                                }
                                                            }
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                            .r = sum;
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                            .i = sumi;
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    },
                                );
                            });
                            crate::port_openmp::parallel(&|| {
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                crate::port_openmp::port_for_static(
                                    1,
                                    n as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_20904: {
                                        i1 = port_first as ::core::ffi::c_int;
                                        while (i1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_21745: {
                                                'port_c_scope_21746: {
                                                    j1 = *is1.offset(myid as isize);
                                                    while j1 <= *ie1.offset(myid as isize) {
                                                        'port_c_scope_21750: {
                                                            let mut sum: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_21753: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_21797: {
                                                                        sum += (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .r * (*(*(*C
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .r + (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .i * (*(*(*C
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .i;
                                                                        sumi += (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .r * (*(*(*C
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .i - (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .i
                                                                            * (*(*(*C.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(j1 as isize))
                                                                            .offset(l as isize))
                                                                            .r;
                                                                    }
                                                                    l += 1;
                                                                }
                                                            }
                                                            (*(*(*H.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                            .r = sum;
                                                            (*(*(*H.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                            .i = sumi;
                                                        }
                                                        j1 += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    },
                                );
                            });
                            BroadCast_ComplexMatrix(
                                CGlobals::mpi_comm_level1,
                                *H.offset(spin as isize),
                                n,
                                is1,
                                ie1,
                                myid,
                                numprocs,
                                stat_send,
                                request_send,
                                request_recv,
                            );
                            'port_c_scope_20906: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_21664: {
                                        'port_c_scope_21665: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_21669: {
                                                    *(*(*C.offset(spin as isize))
                                                        .offset(j1 as isize))
                                                    .offset(i1 as isize) = *(*(*H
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
                            EV_cut0 = 1.0e-9f64;
                            'port_c_scope_20908: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_21514: {
                                        if *koS.offset(i1 as isize) < EV_cut0 {
                                            'port_c_scope_21606: {
                                                (*(*(*C.offset(spin as isize))
                                                    .offset(i1 as isize))
                                                .offset(i1 as isize))
                                                .r += pow(
                                                    *koS.offset(i1 as isize) / EV_cut0,
                                                    -2.0f64,
                                                ) - 1.0f64;
                                            }
                                        }
                                        if 1.0e+3f64
                                            < (*(*(*C.offset(spin as isize)).offset(i1 as isize))
                                                .offset(i1 as isize))
                                            .r
                                        {
                                            'port_c_scope_21518: {
                                                'port_c_scope_21519: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= n {
                                                        'port_c_scope_21540: {
                                                            *(*(*C.offset(spin as isize))
                                                                .offset(i1 as isize))
                                                            .offset(j1 as isize) =
                                                                Complex(0.0f64, 0.0f64);
                                                            *(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize) =
                                                                Complex(0.0f64, 0.0f64);
                                                        }
                                                        j1 += 1;
                                                    }
                                                }
                                                (*(*(*C.offset(spin as isize))
                                                    .offset(i1 as isize))
                                                .offset(i1 as isize))
                                                .r = 1.0e+4f64;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            Eigen_PHH(
                                CGlobals::mpi_comm_level1,
                                *C.offset(spin as isize),
                                *ko.offset(spin as isize),
                                n,
                                n,
                                0 as ::core::ffi::c_int,
                            );
                            if 3 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                'port_c_scope_21440: {
                                    printf(
                                        b"  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                        kloop,
                                        k1,
                                        k2,
                                        k3,
                                    );
                                    'port_c_scope_21442: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_21446: {
                                                printf(
                                                    b"  Eigenvalues of Hks  %2d  %15.12f\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    i1,
                                                    *(*ko.offset(spin as isize))
                                                        .offset(i1 as isize),
                                                );
                                            }
                                            i1 += 1;
                                        }
                                    }
                                }
                            }
                            'port_c_scope_20911: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_21405: {
                                        *(*(*EIGEN.offset(kloop as isize)).offset(spin as isize))
                                            .offset(i1 as isize) =
                                            *(*ko.offset(spin as isize)).offset(i1 as isize);
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_20912: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_21342: {
                                        'port_c_scope_21343: {
                                            j1 = *is1.offset(myid as isize);
                                            while j1 <= *ie1.offset(myid as isize) {
                                                'port_c_scope_21347: {
                                                    *(*(*H.offset(spin as isize))
                                                        .offset(j1 as isize))
                                                    .offset(i1 as isize) = *(*(*C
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
                            'port_c_scope_20913: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_21260: {
                                        'port_c_scope_21261: {
                                            j1 = i1 + 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_21265: {
                                                    Ctmp1 = *(*S.offset(i1 as isize))
                                                        .offset(j1 as isize);
                                                    Ctmp2 = *(*S.offset(j1 as isize))
                                                        .offset(i1 as isize);
                                                    *(*S.offset(i1 as isize)).offset(j1 as isize) =
                                                        Ctmp2;
                                                    *(*S.offset(j1 as isize)).offset(i1 as isize) =
                                                        Ctmp1;
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                            crate::port_openmp::parallel(&|| {
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut sum: ::core::ffi::c_double = 0.;
                                let mut sumi: ::core::ffi::c_double = 0.;
                                crate::port_openmp::port_for_static(
                                    *is1.offset(myid as isize) as ::core::ffi::c_long,
                                    *ie1.offset(myid as isize) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_20914: {
                                        j1 = port_first as ::core::ffi::c_int;
                                        while (j1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_21051: {
                                                'port_c_scope_21052: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n {
                                                        'port_c_scope_21056: {
                                                            sum = 0.0f64;
                                                            sumi = 0.0f64;
                                                            'port_c_scope_21059: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_21101: {
                                                                        sum += (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .r * (*(*(*H
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .r - (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .i * (*(*(*H
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .i;
                                                                        sumi += (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .r * (*(*(*H
                                                                            .offset(
                                                                                spin as isize,
                                                                            ))
                                                                        .offset(j1 as isize))
                                                                        .offset(l as isize))
                                                                        .i + (*(*S
                                                                            .offset(i1 as isize))
                                                                        .offset(l as isize))
                                                                        .i
                                                                            * (*(*(*H.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(j1 as isize))
                                                                            .offset(l as isize))
                                                                            .r;
                                                                    }
                                                                    l += 1;
                                                                }
                                                            }
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                            .r = sum;
                                                            (*(*(*C.offset(spin as isize))
                                                                .offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                            .i = sumi;
                                                        }
                                                        i1 += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    },
                                );
                            });
                            BroadCast_ComplexMatrix(
                                CGlobals::mpi_comm_level1,
                                *C.offset(spin as isize),
                                n,
                                is1,
                                ie1,
                                myid,
                                numprocs,
                                stat_send,
                                request_send,
                                request_recv,
                            );
                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize)).offset(spin as isize) =
                                0 as ::core::ffi::c_int;
                            'port_c_scope_20917: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_20921: {
                                        x = (*(*ko.offset(spin as isize)).offset(i1 as isize)
                                            - CGlobals::ChemP)
                                            * CGlobals::Beta;
                                        if x <= -x_cut {
                                            x = -x_cut;
                                        }
                                        if x_cut <= x {
                                            x = x_cut;
                                        }
                                        FermiF = 1.0f64 / (1.0f64 + exp(x));
                                        if 0.5f64 < FermiF {
                                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                                .offset(spin as isize) = i1;
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                if myid == Host_ID
                    && SpinP_switch == 0 as ::core::ffi::c_int
                    && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                {
                    'port_c_scope_20801: {
                        printf(
                            b"k1=%7.3f k2=%7.3f k3=%7.3f  HOMO = %2d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            k1,
                            k2,
                            k3,
                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                        );
                    }
                } else if myid == Host_ID
                    && SpinP_switch == 1 as ::core::ffi::c_int
                    && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                {
                    'port_c_scope_20804: {
                        printf(
                            b"k1=%7.3f k2=%7.3f k3=%7.3f  HOMO for up-spin   = %2d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            k1,
                            k2,
                            k3,
                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                        );
                        printf(
                            b"k1=%7.3f k2=%7.3f k3=%7.3f  HOMO for down-spin = %2d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            k1,
                            k2,
                            k3,
                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                        );
                    }
                }
                nhomos = CGlobals::num_HOMOs;
                nlumos = CGlobals::num_LUMOs;
                if SpinP_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_20596: {
                        if (*(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            - nhomos
                            + 1 as ::core::ffi::c_int)
                            < 1 as ::core::ffi::c_int
                        {
                            nhomos = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                        if *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            + nlumos
                            > n
                        {
                            nlumos = n - *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                    }
                } else if SpinP_switch == 1 as ::core::ffi::c_int {
                    'port_c_scope_20599: {
                        if (*(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            - nhomos
                            + 1 as ::core::ffi::c_int)
                            < 1 as ::core::ffi::c_int
                        {
                            nhomos = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                        if (*(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            - nhomos
                            + 1 as ::core::ffi::c_int)
                            < 1 as ::core::ffi::c_int
                        {
                            nhomos = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                        }
                        if *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            + nlumos
                            > n
                        {
                            nlumos = n - *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                        if *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            + nlumos
                            > n
                        {
                            nlumos = n - *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                        }
                    }
                }
                'port_c_scope_18986: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_20384: {
                            'port_c_scope_20385: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nhomos {
                                    'port_c_scope_20389: {
                                        j1 = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                            .offset(spin as isize)
                                            - j;
                                        (*(*(*(*(*CGlobals::HOMOs_Coef
                                            .offset(kloop as isize))
                                        .offset(spin as isize))
                                        .offset(j as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .r = *(*(*EIGEN.offset(kloop as isize))
                                            .offset(spin as isize))
                                        .offset(j1 as isize);
                                        'port_c_scope_20392: {
                                            GA_AN = 1 as ::core::ffi::c_int;
                                            while GA_AN <= CGlobals::atomnum {
                                                'port_c_scope_20396: {
                                                    wanA = *CGlobals::WhatSpecies
                                                        .offset(GA_AN as isize);
                                                    tnoA = *CGlobals::Spe_Total_CNO
                                                        .offset(wanA as isize);
                                                    Anum = *MP.offset(GA_AN as isize);
                                                    'port_c_scope_20400: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_20404: {
                                                                (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                    .offset(kloop as isize))
                                                                .offset(spin as isize))
                                                                .offset(j as isize))
                                                                .offset(GA_AN as isize))
                                                                .offset(i as isize))
                                                                .r = (*(*(*C
                                                                    .offset(spin as isize))
                                                                .offset(j1 as isize))
                                                                .offset((Anum + i) as isize))
                                                                .r;
                                                                (*(*(*(*(*CGlobals::HOMOs_Coef
                                                                    .offset(kloop as isize))
                                                                .offset(spin as isize))
                                                                .offset(j as isize))
                                                                .offset(GA_AN as isize))
                                                                .offset(i as isize))
                                                                .i = (*(*(*C
                                                                    .offset(spin as isize))
                                                                .offset(j1 as isize))
                                                                .offset((Anum + i) as isize))
                                                                .i;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                GA_AN += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                'port_c_scope_18987: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_20164: {
                            'port_c_scope_20165: {
                                j = 0 as ::core::ffi::c_int;
                                while j < nlumos {
                                    'port_c_scope_20169: {
                                        j1 = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                            .offset(spin as isize)
                                            + 1 as ::core::ffi::c_int
                                            + j;
                                        (*(*(*(*(*CGlobals::LUMOs_Coef
                                            .offset(kloop as isize))
                                        .offset(spin as isize))
                                        .offset(j as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                        .r = *(*(*EIGEN.offset(kloop as isize))
                                            .offset(spin as isize))
                                        .offset(j1 as isize);
                                        'port_c_scope_20172: {
                                            GA_AN = 1 as ::core::ffi::c_int;
                                            while GA_AN <= CGlobals::atomnum {
                                                'port_c_scope_20176: {
                                                    wanA = *CGlobals::WhatSpecies
                                                        .offset(GA_AN as isize);
                                                    tnoA = *CGlobals::Spe_Total_CNO
                                                        .offset(wanA as isize);
                                                    Anum = *MP.offset(GA_AN as isize);
                                                    'port_c_scope_20180: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_20184: {
                                                                (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                    .offset(kloop as isize))
                                                                .offset(spin as isize))
                                                                .offset(j as isize))
                                                                .offset(GA_AN as isize))
                                                                .offset(i as isize))
                                                                .r = (*(*(*C
                                                                    .offset(spin as isize))
                                                                .offset(j1 as isize))
                                                                .offset((Anum + i) as isize))
                                                                .r;
                                                                (*(*(*(*(*CGlobals::LUMOs_Coef
                                                                    .offset(kloop as isize))
                                                                .offset(spin as isize))
                                                                .offset(j as isize))
                                                                .offset(GA_AN as isize))
                                                                .offset(i as isize))
                                                                .i = (*(*(*C
                                                                    .offset(spin as isize))
                                                                .offset(j1 as isize))
                                                                .offset((Anum + i) as isize))
                                                                .i;
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                GA_AN += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                        }
                        spin += 1;
                    }
                }
                *CGlobals::Bulk_Num_HOMOs.offset(kloop as isize) = nhomos;
                *CGlobals::Bulk_Num_LUMOs.offset(kloop as isize) = nlumos;
                if myid == Host_ID {
                    'port_c_scope_18992: {
                        strcpy(
                            &raw mut file_EV as *mut ::core::ffi::c_char,
                            b".EV\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fnjoint(
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            &raw mut file_EV as *mut ::core::ffi::c_char,
                        );
                        fp_EV = fopen(
                            &raw mut file_EV as *mut ::core::ffi::c_char,
                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if fp_EV != NULL.cast() {
                            'port_c_scope_18997: {
                                if kloop == 0 as ::core::ffi::c_int {
                                    'port_c_scope_20048: {
                                        fprintf(
                                            fp_EV,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"        Eigenvalues (Hartree) and LCAO coefficients        \n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"        at the k-points specified in the input file.       \n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                k1 = *(*kpoint.offset(kloop as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                k2 = *(*kpoint.offset(kloop as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                k3 = *(*kpoint.offset(kloop as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                                fprintf(
                                    fp_EV,
                                    b"\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                fprintf(
                                    fp_EV,
                                    b"   # of k-point = %i\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    kloop + 1 as ::core::ffi::c_int,
                                );
                                fprintf(
                                    fp_EV,
                                    b"   k1=%10.5f k2=%10.5f k3=%10.5f\n\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    k1,
                                    k2,
                                    k3,
                                );
                                fprintf(
                                    fp_EV,
                                    b"   Chemical Potential (Hartree) = %18.14f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::ChemP,
                                );
                                if SpinP_switch == 0 as ::core::ffi::c_int {
                                    'port_c_scope_19908: {
                                        fprintf(
                                            fp_EV,
                                            b"   HOMO = %i\n\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                } else if SpinP_switch == 1 as ::core::ffi::c_int {
                                    'port_c_scope_19911: {
                                        fprintf(
                                            fp_EV,
                                            b"   HOMO for up-spin   = %i\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                                .offset(0 as ::core::ffi::c_int as isize),
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"   HOMO for down-spin = %i\n\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                }
                                fprintf(
                                    fp_EV,
                                    b"   Real (Re) and imaginary (Im) parts of LCAO coefficients\n\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                num0 = 4 as ::core::ffi::c_int;
                                num1 = n / num0
                                    + 1 as ::core::ffi::c_int
                                        * (n % num0 != 0 as ::core::ffi::c_int)
                                            as ::core::ffi::c_int;
                                'port_c_scope_19024: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= SpinP_switch {
                                        'port_c_scope_19034: {
                                            'port_c_scope_19035: {
                                                i = 1 as ::core::ffi::c_int;
                                                while i <= num1 {
                                                    'port_c_scope_19039: {
                                                        fprintf(
                                                            fp_EV,
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        'port_c_scope_19041: {
                                                            i1 = -(2 as ::core::ffi::c_int);
                                                            while i1 <= 0 as ::core::ffi::c_int {
                                                                'port_c_scope_19653: {
                                                                    fprintf(
                                                                        fp_EV,
                                                                        b"                     \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                    'port_c_scope_19655: {
                                                                        j = 1 as ::core::ffi::c_int;
                                                                        while j <= num0 {
                                                                            'port_c_scope_19694: {
                                                                                j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                                                if j1 <= n {
                                                                                    'port_c_scope_19698: {
                                                                                        if i1 == -(2 as ::core::ffi::c_int) {
                                                                                            'port_c_scope_19701: {
                                                                                                if spin == 0 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_19764: {
                                                                                                        fprintf(
                                                                                                            fp_EV,
                                                                                                            b"  %4d (U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                            j1,
                                                                                                        );
                                                                                                        fprintf(
                                                                                                            fp_EV,
                                                                                                            b"          \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                        );
                                                                                                    }
                                                                                                } else if spin == 1 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_19767: {
                                                                                                        fprintf(
                                                                                                            fp_EV,
                                                                                                            b"  %4d (D)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                            j1,
                                                                                                        );
                                                                                                        fprintf(
                                                                                                            fp_EV,
                                                                                                            b"          \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                        );
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        } else if i1 == -(1 as ::core::ffi::c_int) {
                                                                                            'port_c_scope_19704: {
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b"  %8.4f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    *(*(*EIGEN.offset(kloop as isize)).offset(spin as isize))
                                                                                                        .offset(j1 as isize),
                                                                                                );
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b"          \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                );
                                                                                            }
                                                                                        } else if i1 == 0 as ::core::ffi::c_int {
                                                                                            'port_c_scope_19707: {
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b"     Re   \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                );
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b"     Im   \0" as *const u8 as *const ::core::ffi::c_char,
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
                                                                        fp_EV,
                                                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                    if i1
                                                                        == -(1
                                                                            as ::core::ffi::c_int)
                                                                    {
                                                                        fprintf(
                                                                            fp_EV,
                                                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                    if i1 == 0 as ::core::ffi::c_int
                                                                    {
                                                                        fprintf(
                                                                            fp_EV,
                                                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                    }
                                                                }
                                                                i1 += 1;
                                                            }
                                                        }
                                                        Name_Angular
                                                            [0 as ::core::ffi::c_int as usize]
                                                            [0 as ::core::ffi::c_int as usize] =
                                                            b"s          \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [0 as ::core::ffi::c_int as usize] =
                                                            b"px         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize] =
                                                            b"py         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [1 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize] =
                                                            b"pz         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [0 as ::core::ffi::c_int as usize] =
                                                            b"d3z^2-r^2  \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize] =
                                                            b"dx^2-y^2   \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize] =
                                                            b"dxy        \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize] =
                                                            b"dxz        \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [4 as ::core::ffi::c_int as usize] =
                                                            b"dyz        \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [0 as ::core::ffi::c_int as usize] =
                                                            b"f5z^2-3r^2 \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize] =
                                                            b"f5xz^2-xr^2\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize] =
                                                            b"f5yz^2-yr^2\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize] =
                                                            b"fzx^2-zy^2 \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [4 as ::core::ffi::c_int as usize] =
                                                            b"fxyz       \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [5 as ::core::ffi::c_int as usize] =
                                                            b"fx^3-3*xy^2\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [6 as ::core::ffi::c_int as usize] =
                                                            b"f3yx^2-y^3 \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [0 as ::core::ffi::c_int as usize] =
                                                            b"g1         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize] =
                                                            b"g2         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize] =
                                                            b"g3         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize] =
                                                            b"g4         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [4 as ::core::ffi::c_int as usize] =
                                                            b"g5         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [5 as ::core::ffi::c_int as usize] =
                                                            b"g6         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [6 as ::core::ffi::c_int as usize] =
                                                            b"g7         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [7 as ::core::ffi::c_int as usize] =
                                                            b"g8         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Angular
                                                            [4 as ::core::ffi::c_int as usize]
                                                            [8 as ::core::ffi::c_int as usize] =
                                                            b"g9         \0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Multiple
                                                            [0 as ::core::ffi::c_int as usize] =
                                                            b"0\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Multiple
                                                            [1 as ::core::ffi::c_int as usize] =
                                                            b"1\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Multiple
                                                            [2 as ::core::ffi::c_int as usize] =
                                                            b"2\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Multiple
                                                            [3 as ::core::ffi::c_int as usize] =
                                                            b"3\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Multiple
                                                            [4 as ::core::ffi::c_int as usize] =
                                                            b"4\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        Name_Multiple
                                                            [5 as ::core::ffi::c_int as usize] =
                                                            b"5\0" as *const u8
                                                                as *const ::core::ffi::c_char
                                                                as *mut ::core::ffi::c_char;
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        'port_c_scope_19074: {
                                                            Gc_AN = 1 as ::core::ffi::c_int;
                                                            while Gc_AN <= CGlobals::atomnum {
                                                                'port_c_scope_19078: {
                                                                    wan1 = *CGlobals::WhatSpecies
                                                                        .offset(Gc_AN as isize);
                                                                    'port_c_scope_19080: {
                                                                        l = 0 as ::core::ffi::c_int;
                                                                        while l <= Supported_MaxL {
                                                                            'port_c_scope_19084: {
                                                                                'port_c_scope_19085: {
                                                                                    mul = 0 as ::core::ffi::c_int;
                                                                                    while mul
                                                                                        < *(*CGlobals::Spe_Num_CBasis.offset(wan1 as isize))
                                                                                            .offset(l as isize)
                                                                                    {
                                                                                        'port_c_scope_19089: {
                                                                                            'port_c_scope_19090: {
                                                                                                m = 0 as ::core::ffi::c_int;
                                                                                                while m
                                                                                                    < 2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int
                                                                                                {
                                                                                                    'port_c_scope_19094: {
                                                                                                        if l == 0 as ::core::ffi::c_int
                                                                                                            && mul == 0 as ::core::ffi::c_int
                                                                                                            && m == 0 as ::core::ffi::c_int
                                                                                                        {
                                                                                                            fprintf(
                                                                                                                fp_EV,
                                                                                                                b"%4d %3s %s %s\0" as *const u8
                                                                                                                    as *const ::core::ffi::c_char,
                                                                                                                Gc_AN,
                                                                                                                *CGlobals::SpeName.offset(wan1 as isize),
                                                                                                                Name_Multiple[mul as usize],
                                                                                                                Name_Angular[l as usize][m as usize],
                                                                                                            );
                                                                                                        } else {
                                                                                                            fprintf(
                                                                                                                fp_EV,
                                                                                                                b"         %s %s\0" as *const u8
                                                                                                                    as *const ::core::ffi::c_char,
                                                                                                                Name_Multiple[mul as usize],
                                                                                                                Name_Angular[l as usize][m as usize],
                                                                                                            );
                                                                                                        }
                                                                                                        'port_c_scope_19096: {
                                                                                                            j = 1 as ::core::ffi::c_int;
                                                                                                            while j <= num0 {
                                                                                                                'port_c_scope_19112: {
                                                                                                                    j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                                                                                    if (0 as ::core::ffi::c_int) < i1 && j1 <= n {
                                                                                                                        'port_c_scope_19116: {
                                                                                                                            fprintf(
                                                                                                                                fp_EV,
                                                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                                (*(*(*C.offset(spin as isize)).offset(j1 as isize))
                                                                                                                                    .offset(i1 as isize))
                                                                                                                                    .r,
                                                                                                                            );
                                                                                                                            fprintf(
                                                                                                                                fp_EV,
                                                                                                                                b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                                (*(*(*C.offset(spin as isize)).offset(j1 as isize))
                                                                                                                                    .offset(i1 as isize))
                                                                                                                                    .i,
                                                                                                                            );
                                                                                                                        }
                                                                                                                    }
                                                                                                                }
                                                                                                                j += 1;
                                                                                                            }
                                                                                                        }
                                                                                                        fprintf(
                                                                                                            fp_EV,
                                                                                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                        );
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
                                                                Gc_AN += 1;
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
                                fclose(fp_EV);
                            }
                        } else {
                            'port_c_scope_18998: {
                                printf(
                                    b"Failure of saving the EV file.\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                fclose(fp_EV);
                            }
                        }
                    }
                }
            }
            kloop += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_18953: {
            fclose(fp1);
        }
    }
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    free(order_GA as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    'port_c_scope_18539: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_18859: {
                free(*ko.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    free(koS as *mut ::core::ffi::c_void);
    'port_c_scope_18542: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
            'port_c_scope_18788: {
                'port_c_scope_18789: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
                        'port_c_scope_18804: {
                            free(*(*EIGEN.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*EIGEN.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(EIGEN as *mut ::core::ffi::c_void);
    'port_c_scope_18544: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_18725: {
                'port_c_scope_18726: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_18741: {
                            free(*(*H.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*H.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_18546: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_18693: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_18549: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_18620: {
                'port_c_scope_18621: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_18637: {
                            free(*(*C.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(S1 as *mut ::core::ffi::c_void);
    'port_c_scope_18553: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_18572: {
                free(*H1.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(H1 as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
}
unsafe extern "C" fn Band_DFT_MO_NonCol(
    mut nkpoint: ::core::ffi::c_int,
    mut kpoint: *mut *mut ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut ii1: ::core::ffi::c_int = 0;
    let mut jj1: ::core::ffi::c_int = 0;
    let mut jj2: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut num2: ::core::ffi::c_int = 0;
    let mut RnB: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut nhomos: ::core::ffi::c_int = 0;
    let mut nlumos: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut num0: ::core::ffi::c_int = 0;
    let mut num1: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut time0: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut snum_i: ::core::ffi::c_double = 0.;
    let mut snum_j: ::core::ffi::c_double = 0.;
    let mut snum_k: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut Num_State: ::core::ffi::c_double = 0.;
    let mut FermiF: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut Dnum: ::core::ffi::c_double = 0.;
    let mut Dnum2: ::core::ffi::c_double = 0.;
    let mut AcP: ::core::ffi::c_double = 0.;
    let mut ChemP_MAX: ::core::ffi::c_double = 0.;
    let mut ChemP_MIN: ::core::ffi::c_double = 0.;
    let mut S1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RH3: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IH0: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IH1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut IH2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ko: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EIGEN: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut koS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut u2: ::core::ffi::c_double = 0.;
    let mut v2: ::core::ffi::c_double = 0.;
    let mut uv: ::core::ffi::c_double = 0.;
    let mut vu: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut sumE: ::core::ffi::c_double = 0.;
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut Resum: ::core::ffi::c_double = 0.;
    let mut ResumE: ::core::ffi::c_double = 0.;
    let mut Redum: ::core::ffi::c_double = 0.;
    let mut Redum2: ::core::ffi::c_double = 0.;
    let mut Imdum: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut FermiEps: ::core::ffi::c_double = 1.0e-14f64;
    let mut x_cut: ::core::ffi::c_double = 30.0f64;
    let mut OLP_eigen_cut: ::core::ffi::c_double = Threshold_OLP_Eigen;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize] = [[::core::ptr::null_mut::<::core::ffi::c_char>();
        (2 * (Supported_MaxL + 1) + 1) as usize];
        (Supported_MaxL + 1) as usize];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        printf(b"\nBand_DFT_MO start\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    fflush(CGlobals::stdout);
    dtime(&raw mut TStime);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_11437: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_18300: {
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
    order_GA = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut ::core::ffi::c_int;
    My_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_NZeros = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    SP_Atoms = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ko = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    koS = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    EIGEN = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11447: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
            'port_c_scope_18158: {
                let fresh0 = &raw mut *EIGEN.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    H = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11449: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_18119: {
                let fresh1 = &raw mut *H.offset(j as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    S = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11451: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_18080: {
                let fresh2 = &raw mut *S.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            i += 1;
        }
    }
    M1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_11454: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_18030: {
                let fresh3 = &raw mut *C.offset(j as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    stat_send =
        malloc((::core::mem::size_of::<MPI_Status>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Status;
    request_send =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    request_recv =
        malloc((::core::mem::size_of::<MPI_Request>() as size_t).wrapping_mul(numprocs as size_t))
            as *mut MPI_Request;
    is1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie12 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    is2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    ie2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    if numprocs <= n {
        'port_c_scope_17780: {
            av_num = n as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_17849: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_17871: {
                        *is1.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is1.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie1.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = n;
        }
    } else {
        'port_c_scope_17781: {
            'port_c_scope_17782: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_17817: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_17783: {
                ID = n;
                while ID < numprocs {
                    'port_c_scope_17787: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_11465: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_17738: {
                *is12.offset(ID as isize) =
                    2 as ::core::ffi::c_int * *is1.offset(ID as isize) - 1 as ::core::ffi::c_int;
                *ie12.offset(ID as isize) = 2 as ::core::ffi::c_int * *ie1.offset(ID as isize);
            }
            ID += 1;
        }
    }
    MaxN = 2 as ::core::ffi::c_int * n;
    if numprocs <= MaxN {
        'port_c_scope_17579: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_17649: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_17671: {
                        *is2.offset(ID as isize) = (av_num * ID as ::core::ffi::c_double)
                            as ::core::ffi::c_int
                            + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = (av_num
                            * (ID + 1 as ::core::ffi::c_int) as ::core::ffi::c_double)
                            as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            *is2.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
            *ie2.offset((numprocs - 1 as ::core::ffi::c_int) as isize) = MaxN;
        }
    } else {
        'port_c_scope_17580: {
            'port_c_scope_17581: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_17617: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_17582: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_17586: {
                        *is2.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    size_H1 = Get_OneD_HS_Col(
        0 as ::core::ffi::c_int,
        CntOLP,
        &raw mut tmp,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    S1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RH3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    IH0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    IH1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    IH2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size_H1 as size_t),
    ) as *mut ::core::ffi::c_double;
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        CntOLP,
        S1,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        *nh.offset(0 as ::core::ffi::c_int as isize),
        RH0,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        *nh.offset(1 as ::core::ffi::c_int as isize),
        RH1,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        *nh.offset(2 as ::core::ffi::c_int as isize),
        RH2,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    size_H1 = Get_OneD_HS_Col(
        1 as ::core::ffi::c_int,
        *nh.offset(3 as ::core::ffi::c_int as isize),
        RH3,
        MP,
        order_GA,
        My_NZeros,
        SP_NZeros,
        SP_Atoms,
    );
    if CGlobals::SO_switch == 0 as ::core::ffi::c_int
        && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
        && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_17257: {}
    } else {
        'port_c_scope_17258: {
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *ImNL.offset(0 as ::core::ffi::c_int as isize),
                IH0,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *ImNL.offset(1 as ::core::ffi::c_int as isize),
                IH1,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
            size_H1 = Get_OneD_HS_Col(
                1 as ::core::ffi::c_int,
                *ImNL.offset(2 as ::core::ffi::c_int as isize),
                IH2,
                MP,
                order_GA,
                My_NZeros,
                SP_NZeros,
                SP_Atoms,
            );
        }
    }
    dtime(&raw mut SiloopTime);
    'port_c_scope_11484: {
        kloop = 0 as ::core::ffi::c_int;
        while kloop < nkpoint {
            'port_c_scope_11835: {
                if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                    printf(
                        b"kpoint=%i /%i\n\0" as *const u8 as *const ::core::ffi::c_char,
                        kloop + 1 as ::core::ffi::c_int,
                        nkpoint,
                    );
                }
                k1 = *(*kpoint.offset(kloop as isize)).offset(1 as ::core::ffi::c_int as isize);
                k2 = *(*kpoint.offset(kloop as isize)).offset(2 as ::core::ffi::c_int as isize);
                k3 = *(*kpoint.offset(kloop as isize)).offset(3 as ::core::ffi::c_int as isize);
                'port_c_scope_11840: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_17150: {
                            'port_c_scope_17151: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_17155: {
                                        *(*S.offset(i as isize)).offset(j as isize) =
                                            Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_11841: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_17099: {
                            'port_c_scope_17100: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_17104: {
                                        *(*H.offset(i as isize)).offset(j as isize) =
                                            Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Constraint_NCS_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Zeeman_NCS_switch == 0 as ::core::ffi::c_int
                    && CGlobals::Zeeman_NCO_switch == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_16023: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_16585: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_16589: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_16594: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_16598: {
                                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize);
                                                kRn = k1 * l1 as ::core::ffi::c_double
                                                    + k2 * l2 as ::core::ffi::c_double
                                                    + k3 * l3 as ::core::ffi::c_double;
                                                si = sin(2.0f64 * PI * kRn);
                                                co = cos(2.0f64 * PI * kRn);
                                                'port_c_scope_16610: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_16614: {
                                                            'port_c_scope_16615: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_16619: {
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .r += co * *RH0.offset(k as isize);
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .i += si * *RH0.offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co
                                                                            * *RH1
                                                                                .offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si
                                                                            * *RH1
                                                                                .offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            - si * *RH3
                                                                                .offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            + co * *RH3
                                                                                .offset(k as isize);
                                                                        (*(*S.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .r += co * *S1.offset(k as isize);
                                                                        (*(*S.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .i += si * *S1.offset(k as isize);
                                                                        k += 1;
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
                                AN += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_16024: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_16026: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_16030: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_16035: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_16039: {
                                                GB_AN = *(*CGlobals::natn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                Rn = *(*CGlobals::ncn.offset(GA_AN as isize))
                                                    .offset(LB_AN as isize);
                                                wanB =
                                                    *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                                tnoB =
                                                    *CGlobals::Spe_Total_CNO.offset(wanB as isize);
                                                Bnum = *MP.offset(GB_AN as isize);
                                                l1 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                l2 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                l3 = *(*CGlobals::atv_ijk.offset(Rn as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize);
                                                kRn = k1 * l1 as ::core::ffi::c_double
                                                    + k2 * l2 as ::core::ffi::c_double
                                                    + k3 * l3 as ::core::ffi::c_double;
                                                si = sin(2.0f64 * PI * kRn);
                                                co = cos(2.0f64 * PI * kRn);
                                                'port_c_scope_16051: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_16055: {
                                                            'port_c_scope_16056: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_16060: {
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .r
                                                                            += co * *RH0.offset(k as isize)
                                                                                - si * *IH0.offset(k as isize);
                                                                        (*(*H.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .i
                                                                            += si * *RH0.offset(k as isize)
                                                                                + co * *IH0.offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co
                                                                            * *RH1
                                                                                .offset(k as isize)
                                                                            - si * *IH1
                                                                                .offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i + n) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si
                                                                            * *RH1
                                                                                .offset(k as isize)
                                                                            + co * *IH1
                                                                                .offset(k as isize);
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .r += co
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            - si * (*RH3.offset(
                                                                                k as isize,
                                                                            ) + *IH2
                                                                                .offset(
                                                                                    k as isize,
                                                                                ));
                                                                        (*(*H.offset(
                                                                            (Anum + i) as isize,
                                                                        ))
                                                                        .offset(
                                                                            (Bnum + j + n) as isize,
                                                                        ))
                                                                        .i += si
                                                                            * *RH2
                                                                                .offset(k as isize)
                                                                            + co * (*RH3.offset(
                                                                                k as isize,
                                                                            ) + *IH2
                                                                                .offset(
                                                                                    k as isize,
                                                                                ));
                                                                        (*(*S.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .r += co * *S1.offset(k as isize);
                                                                        (*(*S.offset((Anum + i) as isize))
                                                                            .offset((Bnum + j) as isize))
                                                                            .i += si * *S1.offset(k as isize);
                                                                        k += 1;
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
                                AN += 1;
                            }
                        }
                    }
                }
                'port_c_scope_11843: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_15941: {
                            'port_c_scope_15942: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_15946: {
                                        (*(*H.offset((j + n) as isize)).offset(i as isize)).r =
                                            (*(*H.offset(i as isize)).offset((j + n) as isize)).r;
                                        (*(*H.offset((j + n) as isize)).offset(i as isize)).i =
                                            -(*(*H.offset(i as isize)).offset((j + n) as isize)).i;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                Eigen_PHH(
                    CGlobals::mpi_comm_level1,
                    S,
                    koS,
                    n,
                    n,
                    1 as ::core::ffi::c_int,
                );
                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                    'port_c_scope_15879: {
                        printf(
                            b"  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            kloop,
                            k1,
                            k2,
                            k3,
                        );
                        'port_c_scope_15881: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_15885: {
                                    printf(
                                        b"  Eigenvalues of OLP  %2d  %15.12f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i1,
                                        *koS.offset(i1 as isize),
                                    );
                                }
                                i1 += 1;
                            }
                        }
                    }
                }
                'port_c_scope_11846: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_15852: {
                            if *koS.offset(l as isize) < 1.0e-10f64 {
                                *koS.offset(l as isize) = 1.0e-10f64;
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_11847: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        *koS.offset(l as isize) = 1.0f64 / sqrt(*koS.offset(l as isize));
                        l += 1;
                    }
                }
                crate::port_openmp::parallel(&|| {
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    crate::port_openmp::port_for_static(
                        1,
                        n as ::core::ffi::c_long + 1,
                        1,
                        |port_first, port_last| 'port_c_scope_11848: {
                            i1 = port_first as ::core::ffi::c_int;
                            while (i1 as ::core::ffi::c_long) < port_last {
                                'port_c_scope_15738: {
                                    'port_c_scope_15739: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_15743: {
                                                (*(*S.offset(i1 as isize)).offset(j1 as isize)).r =
                                                    (*(*S.offset(i1 as isize)).offset(j1 as isize))
                                                        .r
                                                        * *koS.offset(j1 as isize);
                                                (*(*S.offset(i1 as isize)).offset(j1 as isize)).i =
                                                    (*(*S.offset(i1 as isize)).offset(j1 as isize))
                                                        .i
                                                        * *koS.offset(j1 as isize);
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += 1;
                            }
                        },
                    );
                });
                'port_c_scope_11849: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_15658: {
                            'port_c_scope_15659: {
                                j1 = i1 + 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_15663: {
                                        Ctmp1 = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                        Ctmp2 = *(*S.offset(j1 as isize)).offset(i1 as isize);
                                        *(*S.offset(i1 as isize)).offset(j1 as isize) = Ctmp2;
                                        *(*S.offset(j1 as isize)).offset(i1 as isize) = Ctmp1;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                crate::port_openmp::parallel(&|| {
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    'port_c_scope_11850: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_15293: {
                            i1 = 1 as ::core::ffi::c_int + OMPID;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_15297: {
                                    'port_c_scope_15298: {
                                        j1 = *is1.offset(myid as isize);
                                        while j1 <= *ie1.offset(myid as isize) {
                                            'port_c_scope_15302: {
                                                let mut sum_r0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r1: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i1: ::core::ffi::c_double = 0.0f64;
                                                'port_c_scope_15307: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_15387: {
                                                            sum_r0 +=
                                                                (*(*H.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*S.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .r - (*(*H.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .i;
                                                            sum_i0 +=
                                                                (*(*H.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*S.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .i + (*(*H.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .r;
                                                            sum_r1 +=
                                                                (*(*H.offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                .r * (*(*S.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .r - (*(*H.offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .i;
                                                            sum_i1 +=
                                                                (*(*H.offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                .r * (*(*S.offset(j1 as isize))
                                                                    .offset(l as isize))
                                                                .i + (*(*H.offset(i1 as isize))
                                                                    .offset((n + l) as isize))
                                                                .i * (*(*S
                                                                    .offset(j1 as isize))
                                                                .offset(l as isize))
                                                                .r;
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                (*(*C.offset(
                                                    (2 as ::core::ffi::c_int * j1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(i1 as isize))
                                                .r = sum_r0;
                                                (*(*C.offset(
                                                    (2 as ::core::ffi::c_int * j1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .offset(i1 as isize))
                                                .i = sum_i0;
                                                (*(*C.offset(
                                                    (2 as ::core::ffi::c_int * j1) as isize,
                                                ))
                                                .offset(i1 as isize))
                                                .r = sum_r1;
                                                (*(*C.offset(
                                                    (2 as ::core::ffi::c_int * j1) as isize,
                                                ))
                                                .offset(i1 as isize))
                                                .i = sum_i1;
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                i1 += Nthrds;
                            }
                        }
                    }
                });
                crate::port_openmp::parallel(&|| {
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut jj1: ::core::ffi::c_int = 0;
                    let mut jj2: ::core::ffi::c_int = 0;
                    'port_c_scope_11851: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_14620: {
                            j1 = *is1.offset(myid as isize) + OMPID;
                            while j1 <= *ie1.offset(myid as isize) {
                                'port_c_scope_14624: {
                                    'port_c_scope_14625: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_14629: {
                                                let mut sum_r00: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i00: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r01: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i01: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r10: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i10: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r11: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i11: ::core::ffi::c_double = 0.0f64;
                                                jj1 = 2 as ::core::ffi::c_int * j1
                                                    - 1 as ::core::ffi::c_int;
                                                jj2 = 2 as ::core::ffi::c_int * j1;
                                                'port_c_scope_14640: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_14798: {
                                                            sum_r00 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                .r + (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj1 as isize))
                                                                .offset(l as isize))
                                                                .i;
                                                            sum_i00 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj1 as isize))
                                                                    .offset(l as isize))
                                                                .i - (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj1 as isize))
                                                                .offset(l as isize))
                                                                .r;
                                                            sum_r01 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                .r + (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj1 as isize))
                                                                .offset((l + n) as isize))
                                                                .i;
                                                            sum_i01 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj1 as isize))
                                                                    .offset((l + n) as isize))
                                                                .i - (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj1 as isize))
                                                                .offset((l + n) as isize))
                                                                .r;
                                                            sum_r10 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                .r + (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj2 as isize))
                                                                .offset(l as isize))
                                                                .i;
                                                            sum_i10 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj2 as isize))
                                                                    .offset(l as isize))
                                                                .i - (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj2 as isize))
                                                                .offset(l as isize))
                                                                .r;
                                                            sum_r11 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                .r + (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj2 as isize))
                                                                .offset((l + n) as isize))
                                                                .i;
                                                            sum_i11 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*C.offset(jj2 as isize))
                                                                    .offset((l + n) as isize))
                                                                .i - (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*C
                                                                    .offset(jj2 as isize))
                                                                .offset((l + n) as isize))
                                                                .r;
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                (*(*H.offset(jj1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .r = sum_r00;
                                                (*(*H.offset(jj1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .i = sum_i00;
                                                (*(*H.offset(jj1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ))
                                                .r = sum_r01;
                                                (*(*H.offset(jj1 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ))
                                                .i = sum_i01;
                                                (*(*H.offset(jj2 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .r = sum_r10;
                                                (*(*H.offset(jj2 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1
                                                        - 1 as ::core::ffi::c_int)
                                                        as isize,
                                                ))
                                                .i = sum_i10;
                                                (*(*H.offset(jj2 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ))
                                                .r = sum_r11;
                                                (*(*H.offset(jj2 as isize)).offset(
                                                    (2 as ::core::ffi::c_int * i1) as isize,
                                                ))
                                                .i = sum_i11;
                                            }
                                            i1 += 1;
                                        }
                                    }
                                }
                                j1 += Nthrds;
                            }
                        }
                    }
                });
                BroadCast_ComplexMatrix(
                    CGlobals::mpi_comm_level1,
                    H,
                    2 as ::core::ffi::c_int * n,
                    is12,
                    ie12,
                    myid,
                    numprocs,
                    stat_send,
                    request_send,
                    request_recv,
                );
                {
                    // The original C1393 pragma leaves j1 shared. Keep its storage
                    // and protect only the complete C1396-C1399 inner loop.
                    let j1 = &raw mut j1;
                    crate::port_openmp::parallel(&|| {
                        let mut i1: ::core::ffi::c_int = 0;
                        crate::port_openmp::port_for_static(
                            1,
                            (2 as ::core::ffi::c_int * n) as ::core::ffi::c_long + 1,
                            1,
                            |port_first, port_last| 'port_c_scope_11853: {
                                i1 = port_first as ::core::ffi::c_int;
                                while (i1 as ::core::ffi::c_long) < port_last {
                                    'port_c_scope_14520: {
                                        crate::port_openmp::port_critical(
                                            || 'port_c_scope_14521: {
                                                *j1 = 1 as ::core::ffi::c_int;
                                                while *j1 <= 2 as ::core::ffi::c_int * n {
                                                    'port_c_scope_14525: {
                                                        (*(*C.offset(*j1 as isize))
                                                            .offset(i1 as isize))
                                                        .r = (*(*H.offset(i1 as isize))
                                                            .offset(*j1 as isize))
                                                        .r;
                                                        (*(*C.offset(*j1 as isize))
                                                            .offset(i1 as isize))
                                                        .i = (*(*H.offset(i1 as isize))
                                                            .offset(*j1 as isize))
                                                        .i;
                                                    }
                                                    *j1 += 1;
                                                }
                                            },
                                        );
                                    }
                                    i1 += 1;
                                }
                            },
                        );
                    });
                }
                Eigen_PHH(
                    CGlobals::mpi_comm_level1,
                    C,
                    ko,
                    2 as ::core::ffi::c_int * n,
                    MaxN,
                    0 as ::core::ffi::c_int,
                );
                'port_c_scope_11855: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= MaxN {
                        'port_c_scope_14465: {
                            *(*EIGEN.offset(kloop as isize)).offset(i1 as isize) =
                                *ko.offset(i1 as isize);
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_11856: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_14408: {
                            'port_c_scope_14409: {
                                j1 = *is2.offset(myid as isize);
                                while j1 <= *ie2.offset(myid as isize) {
                                    'port_c_scope_14413: {
                                        *(*H.offset(j1 as isize)).offset(i1 as isize) =
                                            *(*C.offset(i1 as isize)).offset(j1 as isize);
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_11857: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_14326: {
                            'port_c_scope_14327: {
                                j1 = i1 + 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_14331: {
                                        Ctmp1 = *(*S.offset(i1 as isize)).offset(j1 as isize);
                                        Ctmp2 = *(*S.offset(j1 as isize)).offset(i1 as isize);
                                        *(*S.offset(i1 as isize)).offset(j1 as isize) = Ctmp2;
                                        *(*S.offset(j1 as isize)).offset(i1 as isize) = Ctmp1;
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                crate::port_openmp::parallel(&|| {
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut l1: ::core::ffi::c_int = 0;
                    'port_c_scope_11858: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_13963: {
                            j1 = *is2.offset(myid as isize) + OMPID;
                            while j1 <= *ie2.offset(myid as isize) {
                                'port_c_scope_13967: {
                                    'port_c_scope_13968: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_13972: {
                                                let mut sum_r0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r1: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i1: ::core::ffi::c_double = 0.0f64;
                                                l1 = 0 as ::core::ffi::c_int;
                                                'port_c_scope_13978: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_14052: {
                                                            l1 += 1;
                                                            sum_r0 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*H.offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                .r - (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*H
                                                                    .offset(j1 as isize))
                                                                .offset(l1 as isize))
                                                                .i;
                                                            sum_i0 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*H.offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                .i + (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*H
                                                                    .offset(j1 as isize))
                                                                .offset(l1 as isize))
                                                                .r;
                                                            l1 += 1;
                                                            sum_r1 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*H.offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                .r - (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*H
                                                                    .offset(j1 as isize))
                                                                .offset(l1 as isize))
                                                                .i;
                                                            sum_i1 +=
                                                                (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .r * (*(*H.offset(j1 as isize))
                                                                    .offset(l1 as isize))
                                                                .i + (*(*S.offset(i1 as isize))
                                                                    .offset(l as isize))
                                                                .i * (*(*H
                                                                    .offset(j1 as isize))
                                                                .offset(l1 as isize))
                                                                .r;
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                (*(*C.offset(j1 as isize)).offset(i1 as isize)).r =
                                                    sum_r0;
                                                (*(*C.offset(j1 as isize)).offset(i1 as isize)).i =
                                                    sum_i0;
                                                (*(*C.offset(j1 as isize))
                                                    .offset((i1 + n) as isize))
                                                .r = sum_r1;
                                                (*(*C.offset(j1 as isize))
                                                    .offset((i1 + n) as isize))
                                                .i = sum_i1;
                                            }
                                            i1 += 1;
                                        }
                                    }
                                }
                                j1 += Nthrds;
                            }
                        }
                    }
                });
                BroadCast_ComplexMatrix(
                    CGlobals::mpi_comm_level1,
                    C,
                    2 as ::core::ffi::c_int * n,
                    is2,
                    ie2,
                    myid,
                    numprocs,
                    stat_send,
                    request_send,
                    request_recv,
                );
                'port_c_scope_11860: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= MaxN {
                        'port_c_scope_13875: {
                            'port_c_scope_13876: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_13880: {
                                        *(*H.offset(j1 as isize)).offset(i1 as isize) =
                                            *(*C.offset(i1 as isize)).offset(j1 as isize);
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i1 += 1;
                    }
                }
                *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                    .offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_11862: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= MaxN {
                        'port_c_scope_13778: {
                            x = (*ko.offset(i1 as isize) - CGlobals::ChemP) * CGlobals::Beta;
                            if x <= -x_cut {
                                x = -x_cut;
                            }
                            if x_cut <= x {
                                x = x_cut;
                            }
                            FermiF = 1.0f64 / (1.0f64 + exp(x));
                            if 0.5f64 < FermiF {
                                *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) = i1;
                            }
                        }
                        i1 += 1;
                    }
                }
                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                    'port_c_scope_13749: {
                        printf(
                            b"k1=%7.3f k2=%7.3f k3=%7.3f  HOMO = %2d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            k1,
                            k2,
                            k3,
                            *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                        );
                    }
                }
                nhomos = CGlobals::num_HOMOs;
                nlumos = CGlobals::num_LUMOs;
                if (*(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    - nhomos
                    + 1 as ::core::ffi::c_int)
                    < 1 as ::core::ffi::c_int
                {
                    nhomos = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                        .offset(0 as ::core::ffi::c_int as isize);
                }
                if *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    + nlumos
                    > MaxN
                {
                    nlumos = MaxN
                        - *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                }
                'port_c_scope_11868: {
                    j = 0 as ::core::ffi::c_int;
                    while j < nhomos {
                        'port_c_scope_13386: {
                            j1 = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                - j;
                            (*(*(*(*(*CGlobals::HOMOs_Coef.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(j as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r = *(*EIGEN.offset(kloop as isize)).offset(j1 as isize);
                            (*(*(*(*(*CGlobals::HOMOs_Coef.offset(kloop as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(j as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r = *(*EIGEN.offset(kloop as isize)).offset(j1 as isize);
                            'port_c_scope_13390: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_13394: {
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_13398: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_13402: {
                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .r = (*(*H.offset((Anum + i) as isize))
                                                        .offset(j1 as isize))
                                                    .r;
                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .i = (*(*H.offset((Anum + i) as isize))
                                                        .offset(j1 as isize))
                                                    .i;
                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .r = (*(*H.offset((Anum + i + n) as isize))
                                                        .offset(j1 as isize))
                                                    .r;
                                                    (*(*(*(*(*CGlobals::HOMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .i = (*(*H.offset((Anum + i + n) as isize))
                                                        .offset(j1 as isize))
                                                    .i;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    GA_AN += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                'port_c_scope_11869: {
                    j = 0 as ::core::ffi::c_int;
                    while j < nlumos {
                        'port_c_scope_13084: {
                            j1 = *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                + 1 as ::core::ffi::c_int
                                + j;
                            (*(*(*(*(*CGlobals::LUMOs_Coef.offset(kloop as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(j as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r = *(*EIGEN.offset(kloop as isize)).offset(j1 as isize);
                            (*(*(*(*(*CGlobals::LUMOs_Coef.offset(kloop as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(j as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                            .r = *(*EIGEN.offset(kloop as isize)).offset(j1 as isize);
                            'port_c_scope_13088: {
                                GA_AN = 1 as ::core::ffi::c_int;
                                while GA_AN <= CGlobals::atomnum {
                                    'port_c_scope_13092: {
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_13096: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_13100: {
                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .r = (*(*H.offset((Anum + i) as isize))
                                                        .offset(j1 as isize))
                                                    .r;
                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .i = (*(*H.offset((Anum + i) as isize))
                                                        .offset(j1 as isize))
                                                    .i;
                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .r = (*(*H.offset((Anum + i + n) as isize))
                                                        .offset(j1 as isize))
                                                    .r;
                                                    (*(*(*(*(*CGlobals::LUMOs_Coef
                                                        .offset(kloop as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i as isize))
                                                    .i = (*(*H.offset((Anum + i + n) as isize))
                                                        .offset(j1 as isize))
                                                    .i;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    GA_AN += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                *CGlobals::Bulk_Num_HOMOs.offset(kloop as isize) = nhomos;
                *CGlobals::Bulk_Num_LUMOs.offset(kloop as isize) = nlumos;
                if myid == Host_ID {
                    'port_c_scope_11881: {
                        strcpy(
                            &raw mut file_EV as *mut ::core::ffi::c_char,
                            b".EV\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fnjoint(
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                            &raw mut file_EV as *mut ::core::ffi::c_char,
                        );
                        fp_EV = fopen(
                            &raw mut file_EV as *mut ::core::ffi::c_char,
                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if fp_EV != NULL.cast() {
                            'port_c_scope_11886: {
                                if kloop == 0 as ::core::ffi::c_int {
                                    'port_c_scope_12954: {
                                        fprintf(
                                            fp_EV,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"        Eigenvalues (Hartree) and LCAO coefficients        \n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"        at the k-points specified in the input file.       \n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        fprintf(
                                            fp_EV,
                                            b"***********************************************************\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                k1 = *(*kpoint.offset(kloop as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                                k2 = *(*kpoint.offset(kloop as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                                k3 = *(*kpoint.offset(kloop as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                                fprintf(
                                    fp_EV,
                                    b"\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                fprintf(
                                    fp_EV,
                                    b"   # of k-point = %i\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    kloop + 1 as ::core::ffi::c_int,
                                );
                                fprintf(
                                    fp_EV,
                                    b"   k1=%10.5f k2=%10.5f k3=%10.5f\n\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    k1,
                                    k2,
                                    k3,
                                );
                                fprintf(
                                    fp_EV,
                                    b"   Chemical Potential (Hartree) = %18.14f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::ChemP,
                                );
                                fprintf(
                                    fp_EV,
                                    b"   HOMO = %i\n\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *(*CGlobals::Bulk_HOMO.offset(kloop as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                );
                                fprintf(
                                    fp_EV,
                                    b"   Real (Re) and imaginary (Im) parts of LCAO coefficients\n\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                );
                                num0 = 2 as ::core::ffi::c_int;
                                num1 = 2 as ::core::ffi::c_int * n / num0
                                    + 1 as ::core::ffi::c_int
                                        * (2 as ::core::ffi::c_int * n % num0
                                            != 0 as ::core::ffi::c_int)
                                            as ::core::ffi::c_int;
                                'port_c_scope_11916: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= num1 {
                                        'port_c_scope_11926: {
                                            fprintf(
                                                fp_EV,
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            'port_c_scope_11928: {
                                                i1 = -(2 as ::core::ffi::c_int);
                                                while i1 <= 0 as ::core::ffi::c_int {
                                                    'port_c_scope_12617: {
                                                        fprintf(
                                                            fp_EV,
                                                            b"                     \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        'port_c_scope_12619: {
                                                            j = 1 as ::core::ffi::c_int;
                                                            while j <= num0 {
                                                                'port_c_scope_12658: {
                                                                    j1 = num0
                                                                        * (i - 1
                                                                            as ::core::ffi::c_int)
                                                                        + j;
                                                                    if j1
                                                                        <= 2 as ::core::ffi::c_int
                                                                            * n
                                                                    {
                                                                        'port_c_scope_12662: {
                                                                            if i1 == -(2 as ::core::ffi::c_int) {
                                                                                'port_c_scope_12665: {
                                                                                    fprintf(
                                                                                        fp_EV,
                                                                                        b" %4d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        j1,
                                                                                    );
                                                                                    fprintf(
                                                                                        fp_EV,
                                                                                        b"                                   \0" as *const u8
                                                                                            as *const ::core::ffi::c_char,
                                                                                    );
                                                                                }
                                                                            } else if i1 == -(1 as ::core::ffi::c_int) {
                                                                                'port_c_scope_12668: {
                                                                                    fprintf(
                                                                                        fp_EV,
                                                                                        b"   %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        *(*EIGEN.offset(kloop as isize)).offset(j1 as isize),
                                                                                    );
                                                                                    fprintf(
                                                                                        fp_EV,
                                                                                        b"                             \0" as *const u8
                                                                                            as *const ::core::ffi::c_char,
                                                                                    );
                                                                                }
                                                                            } else if i1 == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_12671: {
                                                                                    fprintf(
                                                                                        fp_EV,
                                                                                        b"     Re(U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    );
                                                                                    fprintf(
                                                                                        fp_EV,
                                                                                        b"     Im(U)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    );
                                                                                    fprintf(
                                                                                        fp_EV,
                                                                                        b"     Re(D)\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    );
                                                                                    fprintf(
                                                                                        fp_EV,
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
                                                            fp_EV,
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                        if i1 == -(1 as ::core::ffi::c_int) {
                                                            fprintf(
                                                                fp_EV,
                                                                b"\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                        if i1 == 0 as ::core::ffi::c_int {
                                                            fprintf(
                                                                fp_EV,
                                                                b"\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    }
                                                    i1 += 1;
                                                }
                                            }
                                            Name_Angular[0 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"s          \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[1 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"px         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"py         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[1 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"pz         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"d3z^2-r^2  \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"dx^2-y^2   \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"dxy        \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize] =
                                                b"dxz        \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[2 as ::core::ffi::c_int as usize]
                                                [4 as ::core::ffi::c_int as usize] =
                                                b"dyz        \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"f5z^2-3r^2 \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"f5xz^2-xr^2\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"f5yz^2-yr^2\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize] =
                                                b"fzx^2-zy^2 \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [4 as ::core::ffi::c_int as usize] =
                                                b"fxyz       \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [5 as ::core::ffi::c_int as usize] =
                                                b"fx^3-3*xy^2\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[3 as ::core::ffi::c_int as usize]
                                                [6 as ::core::ffi::c_int as usize] =
                                                b"f3yx^2-y^3 \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [0 as ::core::ffi::c_int as usize] =
                                                b"g1         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize] =
                                                b"g2         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize] =
                                                b"g3         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize] =
                                                b"g4         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [4 as ::core::ffi::c_int as usize] =
                                                b"g5         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [5 as ::core::ffi::c_int as usize] =
                                                b"g6         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [6 as ::core::ffi::c_int as usize] =
                                                b"g7         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [7 as ::core::ffi::c_int as usize] =
                                                b"g8         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Angular[4 as ::core::ffi::c_int as usize]
                                                [8 as ::core::ffi::c_int as usize] =
                                                b"g9         \0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[0 as ::core::ffi::c_int as usize] =
                                                b"0\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[1 as ::core::ffi::c_int as usize] =
                                                b"1\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[2 as ::core::ffi::c_int as usize] =
                                                b"2\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[3 as ::core::ffi::c_int as usize] =
                                                b"3\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[4 as ::core::ffi::c_int as usize] =
                                                b"4\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            Name_Multiple[5 as ::core::ffi::c_int as usize] =
                                                b"5\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char;
                                            i1 = 1 as ::core::ffi::c_int;
                                            'port_c_scope_11961: {
                                                Gc_AN = 1 as ::core::ffi::c_int;
                                                while Gc_AN <= CGlobals::atomnum {
                                                    'port_c_scope_11965: {
                                                        wan1 = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        'port_c_scope_11967: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l <= Supported_MaxL {
                                                                'port_c_scope_11971: {
                                                                    'port_c_scope_11972: {
                                                                        mul =
                                                                            0 as ::core::ffi::c_int;
                                                                        while mul
                                                                            < *(*CGlobals::Spe_Num_CBasis
                                                                                .offset(
                                                                                    wan1 as isize,
                                                                                ))
                                                                            .offset(l as isize)
                                                                        {
                                                                            'port_c_scope_11976: {
                                                                                'port_c_scope_11977: {
                                                                                    m = 0 as ::core::ffi::c_int;
                                                                                    while m
                                                                                        < 2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_11981: {
                                                                                            if l == 0 as ::core::ffi::c_int
                                                                                                && mul == 0 as ::core::ffi::c_int
                                                                                                && m == 0 as ::core::ffi::c_int
                                                                                            {
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b"%4d %3s %s %s\0" as *const u8
                                                                                                        as *const ::core::ffi::c_char,
                                                                                                    Gc_AN,
                                                                                                    *CGlobals::SpeName.offset(wan1 as isize),
                                                                                                    Name_Multiple[mul as usize],
                                                                                                    Name_Angular[l as usize][m as usize],
                                                                                                );
                                                                                            } else {
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b"         %s %s\0" as *const u8
                                                                                                        as *const ::core::ffi::c_char,
                                                                                                    Name_Multiple[mul as usize],
                                                                                                    Name_Angular[l as usize][m as usize],
                                                                                                );
                                                                                            }
                                                                                            'port_c_scope_11983: {
                                                                                                j = 1 as ::core::ffi::c_int;
                                                                                                while j <= num0 {
                                                                                                    'port_c_scope_12028: {
                                                                                                        j1 = num0 * (i - 1 as ::core::ffi::c_int) + j;
                                                                                                        if (0 as ::core::ffi::c_int) < i1
                                                                                                            && j1 <= 2 as ::core::ffi::c_int * n
                                                                                                        {
                                                                                                            'port_c_scope_12032: {
                                                                                                                fprintf(
                                                                                                                    fp_EV,
                                                                                                                    b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                    (*(*H.offset(i1 as isize)).offset(j1 as isize)).r,
                                                                                                                );
                                                                                                                fprintf(
                                                                                                                    fp_EV,
                                                                                                                    b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                    (*(*H.offset(i1 as isize)).offset(j1 as isize)).i,
                                                                                                                );
                                                                                                                fprintf(
                                                                                                                    fp_EV,
                                                                                                                    b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                    (*(*H.offset((i1 + n) as isize)).offset(j1 as isize)).r,
                                                                                                                );
                                                                                                                fprintf(
                                                                                                                    fp_EV,
                                                                                                                    b"  %8.5f\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                    (*(*H.offset((i1 + n) as isize)).offset(j1 as isize)).i,
                                                                                                                );
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    j += 1;
                                                                                                }
                                                                                            }
                                                                                            fprintf(
                                                                                                fp_EV,
                                                                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                            );
                                                                                            if i1 == -(1 as ::core::ffi::c_int) {
                                                                                                fprintf(
                                                                                                    fp_EV,
                                                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                );
                                                                                            }
                                                                                            if i1 == 0 as ::core::ffi::c_int {
                                                                                                fprintf(
                                                                                                    fp_EV,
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
                                                    Gc_AN += 1;
                                                }
                                            }
                                        }
                                        i += 1;
                                    }
                                }
                                fclose(fp_EV);
                            }
                        } else {
                            'port_c_scope_11887: {
                                printf(
                                    b"Failure of saving the EV file.\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                fclose(fp_EV);
                            }
                        }
                    }
                }
                MPI_Barrier(CGlobals::mpi_comm_level1);
            }
            kloop += 1;
        }
    }
    free(stat_send as *mut ::core::ffi::c_void);
    free(request_send as *mut ::core::ffi::c_void);
    free(request_recv as *mut ::core::ffi::c_void);
    free(is1 as *mut ::core::ffi::c_void);
    free(ie1 as *mut ::core::ffi::c_void);
    free(is2 as *mut ::core::ffi::c_void);
    free(ie2 as *mut ::core::ffi::c_void);
    free(is12 as *mut ::core::ffi::c_void);
    free(ie12 as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    free(order_GA as *mut ::core::ffi::c_void);
    free(My_NZeros as *mut ::core::ffi::c_void);
    free(SP_NZeros as *mut ::core::ffi::c_void);
    free(SP_Atoms as *mut ::core::ffi::c_void);
    free(ko as *mut ::core::ffi::c_void);
    free(koS as *mut ::core::ffi::c_void);
    free(S1 as *mut ::core::ffi::c_void);
    free(RH0 as *mut ::core::ffi::c_void);
    free(RH1 as *mut ::core::ffi::c_void);
    free(RH2 as *mut ::core::ffi::c_void);
    free(RH3 as *mut ::core::ffi::c_void);
    free(IH0 as *mut ::core::ffi::c_void);
    free(IH1 as *mut ::core::ffi::c_void);
    free(IH2 as *mut ::core::ffi::c_void);
    'port_c_scope_11509: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
            'port_c_scope_11641: {
                free(*EIGEN.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(EIGEN as *mut ::core::ffi::c_void);
    'port_c_scope_11511: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_11611: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_11513: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_11580: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_11516: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_11541: {
                free(*C.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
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
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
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
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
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
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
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
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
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
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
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
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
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
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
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
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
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
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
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
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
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
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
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
pub struct ompi_request_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}

pub const YOUSO10: ::core::ffi::c_int = 500;

pub const fp_bsize: ::core::ffi::c_int = 2097152;
