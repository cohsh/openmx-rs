// Original source: source/Unfolding_Bands.c.c (not built by the original makefile).
// This translation uses the source variant identified above.
// /**********************************************************************
//   Unfolding_Bands_fast.c
//
//      Unfolding_Bands_fast.c is a subroutine to calculate unfolded weight
//      at given k-points for the file output.
//
//   Log of Band_Unfolding.c:
//
//       6/Jan/2016  Released by Chi-Cheng Lee
//       23/Dec/2023  Modified by M. FUKUDA
//           - Added update_mapN2n
//           - Reconstruct the algorithm for calculating weight.
//           - MPI parallelization.
//
//   Todo:
//   - openmp
//   - NC case
//   - delete tmpelem
//   - delete Elem
//   - delete needless valuables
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
    fn getc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn putc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn fileno(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn log10(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fsync(__fd: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn Cadd(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Cmul(a: dcomplex, b: dcomplex) -> dcomplex;
    fn Conjg(z: dcomplex) -> dcomplex;
    fn RCmul(x: ::core::ffi::c_double, a: dcomplex) -> dcomplex;
    fn Cexp(a: dcomplex) -> dcomplex;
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
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
pub const SEEK_END: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const Threshold_OLP_Eigen: ::core::ffi::c_double = 1.0e-9f64;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

unsafe extern "C" fn MapR(
    i: ::core::ffi::c_int,
    j: ::core::ffi::c_int,
    k: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    // C3263-3268 allocate 21 entries per axis. Check before adding the offset.
    let Port_range = -10..=10;
    if !Port_range.contains(&i) || !Port_range.contains(&j) || !Port_range.contains(&k) {
        crate::port_boundary::Port_unported(
            "Unfolding_Bands.c.c:52 MapR index outside [-10, 10] before the AddR check at line 3191",
        );
    }
    return *(*(*CGlobals::_MapR.offset((i + 10 as ::core::ffi::c_int) as isize))
        .offset((j + 10 as ::core::ffi::c_int) as isize))
    .offset((k + 10 as ::core::ffi::c_int) as isize);
}

pub unsafe extern "C" fn Unfolding_Bands(
    mut nkpoint: ::core::ffi::c_int,
    mut kpoint: *mut *mut ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    if SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_49363: {
            Unfolding_Bands_Col(nkpoint, kpoint, SpinP_switch, nh, CntOLP);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_49366: {
            Unfolding_Bands_NonCol(nkpoint, kpoint, SpinP_switch, nh, ImNL, CntOLP);
        }
    }
}
unsafe extern "C" fn Unfolding_Bands_Col(
    mut nkpoint: ::core::ffi::c_int,
    mut kpoint: *mut *mut ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut coe: ::core::ffi::c_double = 0.;
    let mut a: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut b: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut K: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut K2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut r: [::core::ffi::c_double; 3] = [0.; 3];
    let mut r0: [::core::ffi::c_double; 3] = [0.; 3];
    let mut kj_e: ::core::ffi::c_double = 0.;
    let mut pk1: ::core::ffi::c_double = 0.;
    let mut pk2: ::core::ffi::c_double = 0.;
    let mut pk3: ::core::ffi::c_double = 0.;
    let mut dis2pk: ::core::ffi::c_double = 0.;
    let mut kdis: ::core::ffi::c_double = 0.;
    let mut weight: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut tmp_weight: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut kj_v: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut fracabc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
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
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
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
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut ko: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut M1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EIGEN: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut koS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut S1: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut H1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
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
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_EV0: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_EV1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_EV2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_EV3: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    let mut fd: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut index_thread: ::core::ffi::c_int = 0;
    let mut boundary_id: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut kloopi: ::core::ffi::c_int = 0;
    let mut kloopj: ::core::ffi::c_int = 0;
    let mut array_kloopi: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut array_kloopj: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut iloop: ::core::ffi::c_int = 0;
    let mut total_iloop: ::core::ffi::c_int = 0;
    let mut iloop_start: ::core::ffi::c_int = 0;
    let mut iloop_end: ::core::ffi::c_int = 0;
    let mut array_spin: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut array_i: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut count_k4S: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ir: ::core::ffi::c_int = 0;
    let mut MA: ::core::ffi::c_int = 0;
    let mut MB: ::core::ffi::c_int = 0;
    let mut MO: ::core::ffi::c_int = 0;
    let mut NO: ::core::ffi::c_int = 0;
    let mut mb: ::core::ffi::c_int = 0;
    let mut irn: ::core::ffi::c_int = 0;
    let mut r0x: ::core::ffi::c_int = 0;
    let mut r0y: ::core::ffi::c_int = 0;
    let mut r0z: ::core::ffi::c_int = 0;
    let mut dtmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    dtime(&raw mut Stime);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_35663: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"                 Unfolding of Bands \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut TStime);
    update_mapN2n(CGlobals::unfold_mapN2n);
    getnorbperatom();
    CGlobals::exitcode = 0 as ::core::ffi::c_int;
    buildMapRlist();
    if CGlobals::exitcode == 1 as ::core::ffi::c_int {
        'port_c_scope_35561: {
            'port_c_scope_35562: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
            'port_c_scope_35566: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
            return;
        }
    }
    a = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    b = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    c = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    *a.offset(0 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *a.offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *a.offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    *b.offset(0 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(1 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *b.offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(1 as ::core::ffi::c_int as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *b.offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(1 as ::core::ffi::c_int as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    *c.offset(0 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(2 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *c.offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(2 as ::core::ffi::c_int as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *c.offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(2 as ::core::ffi::c_int as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    buildtabr4RN(a, b, c, CGlobals::unfold_origin, CGlobals::unfold_mapN2n);
    if CGlobals::exitcode == 1 as ::core::ffi::c_int {
        'port_c_scope_35294: {
            'port_c_scope_35295: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
            'port_c_scope_35299: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
            free(a as *mut ::core::ffi::c_void);
            free(b as *mut ::core::ffi::c_void);
            free(c as *mut ::core::ffi::c_void);
            return;
        }
    }
    if myid == Host_ID && (1 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_35139: {
            printf(
                b"Reference origin is set to (%f %f %f) (Bohr)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                *CGlobals::unfold_origin.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::unfold_origin.offset(1 as ::core::ffi::c_int as isize),
                *CGlobals::unfold_origin.offset(2 as ::core::ffi::c_int as isize),
            );
            printf(
                b"Supercell_lattice_vector atom Reference_lattice_vector atom\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            'port_c_scope_35142: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR {
                    'port_c_scope_35158: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::atomnum {
                            printf(
                                b"(%i %i %i) %i <==> (%i %i %i) %i\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                *(*CGlobals::Rlist.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*CGlobals::Rlist.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*CGlobals::Rlist.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                j + 1 as ::core::ffi::c_int,
                                *(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                *CGlobals::unfold_mapN2n.offset(j as isize),
                            );
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    coe = CGlobals::Cell_Volume / volume(a, b, c);
    fracabc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_22722: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            let fresh20 = &raw mut *fracabc.offset(i as isize);
            *fresh20 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut ::core::ffi::c_double;
            i += 1;
        }
    }
    abc_by_ABC(fracabc);
    determine_kpts(nkpoint, kpoint);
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
    'port_c_scope_22731: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_34975: {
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
    'port_c_scope_22733: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_34927: {
                let fresh21 = &raw mut *ko.offset(i as isize);
                *fresh21 = malloc(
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
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_22736: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_34865: {
                let fresh22 = &raw mut *EIGEN.offset(j as isize);
                *fresh22 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    H = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_22738: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_34779: {
                let fresh23 = &raw mut *H.offset(i as isize);
                *fresh23 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_34781: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_34785: {
                            let fresh24 = &raw mut *(*H.offset(i as isize)).offset(j as isize);
                            *fresh24 = malloc(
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
    'port_c_scope_22740: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_34732: {
                let fresh25 = &raw mut *S.offset(i as isize);
                *fresh25 = malloc(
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
    'port_c_scope_22743: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_34632: {
                let fresh26 = &raw mut *C.offset(i as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_34634: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_34638: {
                            let fresh27 = &raw mut *(*C.offset(i as isize)).offset(j as isize);
                            *fresh27 = malloc(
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
        'port_c_scope_34424: {
            av_num = n as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_34494: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_34516: {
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
        'port_c_scope_34425: {
            'port_c_scope_34426: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_34462: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_34427: {
                ID = n;
                while ID < numprocs {
                    'port_c_scope_34431: {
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
    'port_c_scope_22753: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_34349: {
                let fresh28 = &raw mut *H1.offset(spin as isize);
                *fresh28 = malloc(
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
        'port_c_scope_34238: {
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
        'port_c_scope_34239: {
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
    count_k4S = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut ::core::ffi::c_int;
    k = 0 as ::core::ffi::c_int;
    'port_c_scope_22758: {
        MA = 0 as ::core::ffi::c_int;
        while MA < CGlobals::atomnum {
            'port_c_scope_34117: {
                *count_k4S.offset(MA as isize) = k;
                GA_AN = *order_GA.offset((MA + 1 as ::core::ffi::c_int) as isize);
                wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                'port_c_scope_34122: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_34126: {
                            Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize)).offset(h_AN as isize);
                            wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            TNO2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                            k = k + TNO1 * TNO2;
                        }
                        h_AN += 1;
                    }
                }
            }
            MA += 1;
        }
    }
    dtime(&raw mut SiloopTime);
    K = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    K2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    {
        // Original shared locals written by C398: same-name raw views of their storage.
        let Nthrds = &raw mut Nthrds;
        crate::port_openmp::parallel(&|| {
            // Original C398 private bindings; the join precedes the original continuation.

            'port_c_scope_22762: {
                // Original C400-C400 race on shared Nthrds: only these original statements are serialized.
                crate::port_openmp::port_critical(|| {
                    (*Nthrds) = omp_get_num_threads();
                });
            }
        });
    }
    tmp_weight = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(Nthrds as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_22764: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_34009: {
                let fresh29 = &raw mut *tmp_weight.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::atomnum as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_34011: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum {
                        'port_c_scope_34015: {
                            let fresh30 =
                                &raw mut *(*tmp_weight.offset(i as isize)).offset(j as isize);
                            *fresh30 =
                                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                    *CGlobals::Norbperatom.offset(j as isize) as size_t,
                                )) as *mut dcomplex;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    weight = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_22766: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            let fresh31 = &raw mut *weight.offset(i as isize);
            *fresh31 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(*CGlobals::Norbperatom.offset(i as isize) as size_t),
            ) as *mut dcomplex;
            i += 1;
        }
    }
    kj_v = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_22768: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            let fresh32 = &raw mut *kj_v.offset(j as isize);
            *fresh32 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(*CGlobals::Norbperatom.offset(j as isize) as size_t),
            ) as *mut dcomplex;
            j += 1;
        }
    }
    Name_Angular[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"s          \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"px         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"py         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"pz         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"d3z^2-r^2  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"dx^2-y^2   \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"dxy        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"dxz        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"dyz        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"f5z^2-3r^2 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"f5xz^2-xr^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"f5yz^2-yr^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"fzx^2-zy^2 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"fxyz       \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        b"fx^3-3*xy^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
        b"f3yx^2-y^3 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"g1         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"g2         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"g3         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"g4         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"g5         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        b"g6         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
        b"g7         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
        b"g8         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][8 as ::core::ffi::c_int as usize] =
        b"g9         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[0 as ::core::ffi::c_int as usize] =
        b"0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[1 as ::core::ffi::c_int as usize] =
        b"1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[2 as ::core::ffi::c_int as usize] =
        b"2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[3 as ::core::ffi::c_int as usize] =
        b"3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[4 as ::core::ffi::c_int as usize] =
        b"4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[5 as ::core::ffi::c_int as usize] =
        b"5\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    if myid == Host_ID {
        'port_c_scope_32909: {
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
                'port_c_scope_32914: {
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
                        b"          Unfolding calculation for band structure         \n\0"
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
                    fprintf(
                        fp_EV,
                        b"                                                                          \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" Origin of the Reference cell is set to (%f %f %f) (Bohr).\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        *CGlobals::unfold_origin.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::unfold_origin.offset(1 as ::core::ffi::c_int as isize),
                        *CGlobals::unfold_origin.offset(2 as ::core::ffi::c_int as isize),
                    );
                    fprintf(
                        fp_EV,
                        b" Unfolded weights at specified k points are stored in System.Name.unfold_totup(dn).\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" Individual orbital weights are stored in System.Name.unfold_orbup(dn).\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" The format is: k_dis(Bohr^{-1})  energy(eV)  weight.\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" The sequence for the orbital weights in System.Name.unfold_orbup(dn) is given below.\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    i1 = 1 as ::core::ffi::c_int;
                    'port_c_scope_32942: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_33288: {
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                'port_c_scope_33290: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= Supported_MaxL {
                                        'port_c_scope_33294: {
                                            'port_c_scope_33295: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan1 as isize))
                                                    .offset(l as isize)
                                                {
                                                    'port_c_scope_33299: {
                                                        'port_c_scope_33300: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < 2 as ::core::ffi::c_int * l
                                                                + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_33304: {
                                                                    fprintf(
                                                                        fp_EV,
                                                                        b"  %4d \0" as *const u8 as *const ::core::ffi::c_char,
                                                                        i1,
                                                                    );
                                                                    if l == 0 as ::core::ffi::c_int
                                                                        && mul == 0
                                                                            as ::core::ffi::c_int
                                                                        && m == 0
                                                                            as ::core::ffi::c_int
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
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_EV,
                        b"\n  The total number of calculated k points is %i.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::totnkpts,
                    );
                    fprintf(
                        fp_EV,
                        b"  The number of calculated k points on each path is \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"  For each path: (\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_32947: {
                        i = 0 as ::core::ffi::c_int;
                        while i < nkpoint {
                            'port_c_scope_33231: {
                                fprintf(
                                    fp_EV,
                                    b" %i\0" as *const u8 as *const ::core::ffi::c_char,
                                    *CGlobals::np.offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_EV,
                        b" )\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"                 ka         kb         kc\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    kloop = 0 as ::core::ffi::c_int;
                    'port_c_scope_32952: {
                        i = 0 as ::core::ffi::c_int;
                        while i < nkpoint {
                            'port_c_scope_32970: {
                                'port_c_scope_32971: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < *CGlobals::np.offset(i as isize) {
                                        'port_c_scope_32975: {
                                            kloop += 1;
                                            if *CGlobals::np.offset(i as isize)
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_32979: {
                                                    fprintf(
                                                        fp_EV,
                                                        b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        kloop,
                                                        CGlobals::totnkpts,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ),
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ),
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ),
                                                    );
                                                    fflush(CGlobals::stdout);
                                                }
                                            } else {
                                                'port_c_scope_32980: {
                                                    fprintf(
                                                        fp_EV,
                                                        b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        kloop,
                                                        CGlobals::totnkpts,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ) + j as ::core::ffi::c_double
                                                            * (*(*kpoint.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) - *(*kpoint.offset(i as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            / *CGlobals::np.offset(i as isize)
                                                                as ::core::ffi::c_double,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ) + j as ::core::ffi::c_double
                                                            * (*(*kpoint.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ) - *(*kpoint.offset(i as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            / *CGlobals::np.offset(i as isize)
                                                                as ::core::ffi::c_double,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ) + j as ::core::ffi::c_double
                                                            * (*(*kpoint.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ) - *(*kpoint.offset(i as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            / *CGlobals::np.offset(i as isize)
                                                                as ::core::ffi::c_double,
                                                    );
                                                    fflush(CGlobals::stdout);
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
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fclose(fp_EV);
                }
            } else {
                'port_c_scope_32915: {
                    printf(
                        b"Failure of saving the EV file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV);
                }
            }
        }
    }
    if SpinP_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_32573: {
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_totup_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                digit,
                myid,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV == NULL.cast() {
                'port_c_scope_32856: {
                    printf(
                        b"Failure of saving the System.Name.unfold_totup file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV);
                }
            }
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_orbup_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                digit,
                myid,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV1 = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV1 == NULL.cast() {
                'port_c_scope_32806: {
                    printf(
                        b"Failure of saving the System.Name.unfold_orbup file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV1);
                }
            }
        }
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_32576: {
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_totup_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                digit,
                myid,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV == NULL.cast() {
                'port_c_scope_32745: {
                    printf(
                        b"Failure of saving the System.Name.unfold_totup file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV);
                }
            }
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_orbup_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                digit,
                myid,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV1 = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV1 == NULL.cast() {
                'port_c_scope_32695: {
                    printf(
                        b"Failure of saving the System.Name.unfold_orbup file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV1);
                }
            }
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_totdn_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                digit,
                myid,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV2 = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV2 == NULL.cast() {
                'port_c_scope_32645: {
                    printf(
                        b"Failure of saving the System.Name.unfold_totdn file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV2);
                }
            }
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_orbdn_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                digit,
                myid,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV3 = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV3 == NULL.cast() {
                'port_c_scope_32594: {
                    printf(
                        b"Failure of saving the System.Name.unfold_orbdn file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV3);
                }
            }
        }
    }
    let mut kpt0: ::core::ffi::c_double = 0.;
    let mut kpt1: ::core::ffi::c_double = 0.;
    let mut kpt2: ::core::ffi::c_double = 0.;
    if myid == Host_ID {
        'port_c_scope_30020: {
            strcpy(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_plotexample\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV0 = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV0 == NULL.cast() {
                'port_c_scope_32522: {
                    printf(
                        b"Failure of saving the System.Name.unfold_plotexample file.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV0);
                }
            }
            fprintf(
                fp_EV0,
                b"set yrange [%f:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::unfold_lbound * eV2Hartree,
                CGlobals::unfold_ubound * eV2Hartree,
            );
            fprintf(
                fp_EV0,
                b"set ylabel 'Energy (eV)'\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_EV0,
                b"set xtics(\0" as *const u8 as *const ::core::ffi::c_char,
            );
            pk1 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk2 = -coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk3 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize));
            kdis = 0.0f64;
            'port_c_scope_30032: {
                kloopi = 0 as ::core::ffi::c_int;
                while kloopi < nkpoint {
                    'port_c_scope_31282: {
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                        k1 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k2 = -coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k3 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize));
                        *K.offset(0 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize];
                        *K.offset(1 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize];
                        *K.offset(2 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize];
                        *K2.offset(0 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize];
                        *K2.offset(1 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize];
                        *K2.offset(2 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize];
                        dis2pk = distwovec(K, K2);
                        kdis += dis2pk;
                        if kloopi == nkpoint - 1 as ::core::ffi::c_int {
                            fprintf(
                                fp_EV0,
                                b"'%s' %f)\n\0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::unfold_kpoint_name.offset(kloopi as isize),
                                kdis,
                            );
                        } else {
                            fprintf(
                                fp_EV0,
                                b"'%s' %f,\0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::unfold_kpoint_name.offset(kloopi as isize),
                                kdis,
                            );
                        }
                        pk1 = k1;
                        pk2 = k2;
                        pk3 = k3;
                    }
                    kloopi += 1;
                }
            }
            pk1 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk2 = -coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk3 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize));
            fprintf(
                fp_EV0,
                b"set xrange [0:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                kdis,
            );
            fprintf(
                fp_EV0,
                b"set arrow nohead from 0,0 to %f,0\n\0" as *const u8 as *const ::core::ffi::c_char,
                kdis,
            );
            kdis = 0.0f64;
            'port_c_scope_30039: {
                kloopi = 1 as ::core::ffi::c_int;
                while kloopi < nkpoint - 1 as ::core::ffi::c_int {
                    'port_c_scope_30063: {
                        fprintf(
                            fp_EV0,
                            b"set arrow nohead from \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                        k1 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k2 = -coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k3 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize));
                        *K.offset(0 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize];
                        *K.offset(1 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize];
                        *K.offset(2 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize];
                        *K2.offset(0 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize];
                        *K2.offset(1 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize];
                        *K2.offset(2 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize];
                        dis2pk = distwovec(K, K2);
                        kdis += dis2pk;
                        fprintf(
                            fp_EV0,
                            b"%f,%f to %f,%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            kdis,
                            CGlobals::unfold_lbound * eV2Hartree,
                            kdis,
                            CGlobals::unfold_ubound * eV2Hartree,
                        );
                        pk1 = k1;
                        pk2 = k2;
                        pk3 = k3;
                    }
                    kloopi += 1;
                }
            }
            fprintf(
                fp_EV0,
                b"set style circle radius 0\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_EV0,
                b"plot '%s.unfold_totup' using 1:2:($3)*0.05 notitle with circles lc rgb 'red'\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
        }
    }
    pk1 = coe
        * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize))
        - coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
        + coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(3 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize));
    pk2 = -coe
        * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize))
        + coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
        - coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(3 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize));
    pk3 = coe
        * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
        - coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
        + coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(3 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize));
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_29511: {
            printf(
                b" The number of selected k points is %i.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::totnkpts,
            );
            printf(b" For each path: (\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_29514: {
                i = 0 as ::core::ffi::c_int;
                while i < nkpoint {
                    'port_c_scope_29531: {
                        printf(
                            b" %i\0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::np.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            printf(b" )\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"                 ka         kb         kc\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    array_kloopi = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::totnkpts + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    array_kloopj = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::totnkpts + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    kloopi = 0 as ::core::ffi::c_int;
    kloopj = 0 as ::core::ffi::c_int;
    'port_c_scope_22813: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_29423: {
                *array_kloopi.offset(kloop as isize) = kloopi;
                *array_kloopj.offset(kloop as isize) = kloopj;
                kloopj += 1;
                if kloopj == *CGlobals::np.offset(kloopi as isize) {
                    'port_c_scope_29429: {
                        kloopi += 1;
                        kloopj = 0 as ::core::ffi::c_int;
                    }
                }
            }
            kloop += 1;
        }
    }
    kdis = 0.0f64;
    'port_c_scope_22815: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_24251: {
                kloopi = *array_kloopi.offset(kloop as isize);
                kloopj = *array_kloopj.offset(kloop as isize);
                if *CGlobals::np.offset(kloopi as isize) == 1 as ::core::ffi::c_int {
                    'port_c_scope_29205: {
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                    }
                } else {
                    'port_c_scope_29206: {
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            + kloopj as ::core::ffi::c_double
                                * (*(*kpoint.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*kpoint.offset(kloopi as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                / *CGlobals::np.offset(kloopi as isize) as ::core::ffi::c_double;
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            + kloopj as ::core::ffi::c_double
                                * (*(*kpoint.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*kpoint.offset(kloopi as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                / *CGlobals::np.offset(kloopi as isize) as ::core::ffi::c_double;
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            + kloopj as ::core::ffi::c_double
                                * (*(*kpoint.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                    - *(*kpoint.offset(kloopi as isize))
                                        .offset(3 as ::core::ffi::c_int as isize))
                                / *CGlobals::np.offset(kloopi as isize) as ::core::ffi::c_double;
                    }
                }
                if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                    'port_c_scope_29155: {
                        if kloop == CGlobals::totnkpts {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                kpt0,
                                kpt1,
                                kpt2,
                            );
                        } else {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                kpt0,
                                kpt1,
                                kpt2,
                            );
                        }
                    }
                }
                k1 = coe
                    * kpt0
                    * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                    - coe
                        * kpt1
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                    + coe
                        * kpt2
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize));
                k2 = -coe
                    * kpt0
                    * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                    + coe
                        * kpt1
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                    - coe
                        * kpt2
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize));
                k3 = coe
                    * kpt0
                    * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                    - coe
                        * kpt1
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                    + coe
                        * kpt2
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize));
                'port_c_scope_24259: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_28722: {
                            'port_c_scope_28723: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_28727: {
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
                'port_c_scope_24261: {
                    AN = 1 as ::core::ffi::c_int;
                    while AN <= CGlobals::atomnum {
                        'port_c_scope_28435: {
                            GA_AN = *order_GA.offset(AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_28440: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_28444: {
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
                                        'port_c_scope_28456: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_28460: {
                                                    'port_c_scope_28461: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_28465: {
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
                    'port_c_scope_28370: {
                        printf(
                            b"  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            kloop,
                            k1,
                            k2,
                            k3,
                        );
                        'port_c_scope_28372: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_28376: {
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
                'port_c_scope_24264: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_28343: {
                            if *koS.offset(l as isize) < 0.0f64 {
                                *koS.offset(l as isize) = 1.0e-14f64;
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_24265: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        *M1.offset(l as isize) = 1.0f64 / sqrt(*koS.offset(l as isize));
                        l += 1;
                    }
                }
                'port_c_scope_24266: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_28229: {
                            'port_c_scope_28230: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_28234: {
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
                'port_c_scope_24267: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_26315: {
                            'port_c_scope_26316: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_28176: {
                                        'port_c_scope_28177: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_28181: {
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
                            'port_c_scope_26318: {
                                AN = 1 as ::core::ffi::c_int;
                                while AN <= CGlobals::atomnum {
                                    'port_c_scope_27858: {
                                        GA_AN = *order_GA.offset(AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_27863: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_27867: {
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
                                                    'port_c_scope_27879: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_27883: {
                                                                'port_c_scope_27884: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_27888: {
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
                            'port_c_scope_26319: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_27778: {
                                        'port_c_scope_27779: {
                                            j1 = i1 + 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_27783: {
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
                                // Original C961 private bindings; the join precedes the original continuation.
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                crate::port_openmp::port_for_static(
                                    (*is1.offset(myid as isize)) as ::core::ffi::c_long,
                                    (*ie1.offset(myid as isize)) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_26320: {
                                        j1 = port_first as ::core::ffi::c_int;
                                        while (j1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_27209: {
                                                'port_c_scope_27210: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n - 1 as ::core::ffi::c_int {
                                                        'port_c_scope_27394: {
                                                            let mut sum0: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sum1: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi0: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi1: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_27397: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_27489: {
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
                                                'port_c_scope_27211: {
                                                    while i1 <= n {
                                                        'port_c_scope_27214: {
                                                            let mut sum: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_27217: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_27261: {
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
                                // Original C1003 private bindings; the join precedes the original continuation.
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                crate::port_openmp::port_for_static(
                                    (1 as ::core::ffi::c_int) as ::core::ffi::c_long,
                                    (n) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_26321: {
                                        i1 = port_first as ::core::ffi::c_int;
                                        while (i1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_27004: {
                                                'port_c_scope_27005: {
                                                    j1 = *is1.offset(myid as isize);
                                                    while j1 <= *ie1.offset(myid as isize) {
                                                        'port_c_scope_27009: {
                                                            let mut sum: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_27012: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_27056: {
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
                            'port_c_scope_26323: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_26923: {
                                        'port_c_scope_26924: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_26928: {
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
                            'port_c_scope_26325: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_26774: {
                                        if *koS.offset(i1 as isize) < EV_cut0 {
                                            'port_c_scope_26866: {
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
                                            'port_c_scope_26778: {
                                                'port_c_scope_26779: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= n {
                                                        'port_c_scope_26800: {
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
                            'port_c_scope_26327: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_26718: {
                                        *(*EIGEN.offset(spin as isize)).offset(i1 as isize) =
                                            *(*ko.offset(spin as isize)).offset(i1 as isize);
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_26328: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_26655: {
                                        'port_c_scope_26656: {
                                            j1 = *is1.offset(myid as isize);
                                            while j1 <= *ie1.offset(myid as isize) {
                                                'port_c_scope_26660: {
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
                            'port_c_scope_26329: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_26573: {
                                        'port_c_scope_26574: {
                                            j1 = i1 + 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_26578: {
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
                                // Original C1089 private bindings; the join precedes the original continuation.
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut sum: ::core::ffi::c_double = 0.;
                                let mut sumi: ::core::ffi::c_double = 0.;
                                crate::port_openmp::port_for_static(
                                    (*is1.offset(myid as isize)) as ::core::ffi::c_long,
                                    (*ie1.offset(myid as isize)) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_26330: {
                                        j1 = port_first as ::core::ffi::c_int;
                                        while (j1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_26363: {
                                                'port_c_scope_26364: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n {
                                                        'port_c_scope_26368: {
                                                            sum = 0.0f64;
                                                            sumi = 0.0f64;
                                                            'port_c_scope_26371: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_26414: {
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
                        }
                        spin += 1;
                    }
                }
                MPI_Barrier(CGlobals::mpi_comm_level1);
                *K.offset(0 as ::core::ffi::c_int as isize) = k1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
                *K.offset(1 as ::core::ffi::c_int as isize) = k1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
                *K.offset(2 as ::core::ffi::c_int as isize) = k1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
                *K2.offset(0 as ::core::ffi::c_int as isize) = pk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + pk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + pk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *K2.offset(1 as ::core::ffi::c_int as isize) = pk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + pk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + pk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *K2.offset(2 as ::core::ffi::c_int as isize) = pk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + pk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + pk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                dis2pk = distwovec(K, K2);
                kdis += dis2pk;
                iloop = 0 as ::core::ffi::c_int;
                'port_c_scope_24278: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_25984: {
                            'port_c_scope_25985: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= n {
                                    'port_c_scope_25989: {
                                        if *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                            - CGlobals::ChemP
                                            <= CGlobals::unfold_ubound
                                            && *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                                - CGlobals::ChemP
                                                >= CGlobals::unfold_lbound
                                        {
                                            'port_c_scope_25992: {
                                                iloop += 1;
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
                total_iloop = iloop;
                array_spin = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(total_iloop as size_t),
                ) as *mut ::core::ffi::c_int;
                array_i = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(total_iloop as size_t),
                ) as *mut ::core::ffi::c_int;
                iloop = 0 as ::core::ffi::c_int;
                'port_c_scope_24283: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_25870: {
                            'port_c_scope_25871: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= n {
                                    'port_c_scope_25875: {
                                        if *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                            - CGlobals::ChemP
                                            <= CGlobals::unfold_ubound
                                            && *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                                - CGlobals::ChemP
                                                >= CGlobals::unfold_lbound
                                        {
                                            'port_c_scope_25878: {
                                                *array_spin.offset(iloop as isize) = spin;
                                                *array_i.offset(iloop as isize) = i;
                                                iloop += 1;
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
                if numprocs > total_iloop {
                    'port_c_scope_25750: {
                        if myid < total_iloop {
                            'port_c_scope_25838: {
                                iloop_start = myid;
                                iloop_end = iloop_start;
                            }
                        } else {
                            'port_c_scope_25839: {
                                iloop_start = 0 as ::core::ffi::c_int;
                                iloop_end = -(1 as ::core::ffi::c_int);
                            }
                        }
                    }
                } else {
                    'port_c_scope_25751: {
                        boundary_id = total_iloop % numprocs;
                        if myid < boundary_id {
                            'port_c_scope_25755: {
                                iloop_start =
                                    myid * (total_iloop / numprocs + 1 as ::core::ffi::c_int);
                                iloop_end = iloop_start + total_iloop / numprocs;
                            }
                        } else {
                            'port_c_scope_25756: {
                                iloop_start = boundary_id
                                    * (total_iloop / numprocs + 1 as ::core::ffi::c_int)
                                    + (myid - boundary_id) * (total_iloop / numprocs);
                                iloop_end =
                                    iloop_start + total_iloop / numprocs - 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                'port_c_scope_24285: {
                    iloop = iloop_start;
                    while iloop <= iloop_end {
                        'port_c_scope_24326: {
                            spin = *array_spin.offset(iloop as isize);
                            i = *array_i.offset(iloop as isize);
                            kj_e = *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                - CGlobals::ChemP;
                            i1 = 1 as ::core::ffi::c_int;
                            let mut iorb: ::core::ffi::c_int = 0;
                            'port_c_scope_24332: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_25571: {
                                        iorb = 0 as ::core::ffi::c_int;
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        'port_c_scope_25574: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l <= Supported_MaxL {
                                                'port_c_scope_25578: {
                                                    'port_c_scope_25579: {
                                                        mul = 0 as ::core::ffi::c_int;
                                                        while mul
                                                            < *(*CGlobals::Spe_Num_CBasis
                                                                .offset(wan1 as isize))
                                                            .offset(l as isize)
                                                        {
                                                            'port_c_scope_25583: {
                                                                'port_c_scope_25584: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < 2
                                                                        as ::core::ffi::c_int
                                                                        * l
                                                                        + 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_25588: {
                                                                            *(*kj_v.offset((Gc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(iorb as isize) = Complex(
                                                                                (*(*(*C.offset(spin as isize)).offset(i as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .r,
                                                                                (*(*(*C.offset(spin as isize)).offset(i as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .i,
                                                                            );
                                                                            i1 += 1;
                                                                            iorb += 1;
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
                            'port_c_scope_24333: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_25512: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::atomnum {
                                            'port_c_scope_25516: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *CGlobals::Norbperatom.offset(k as isize)
                                                {
                                                    *(*(*tmp_weight.offset(l as isize))
                                                        .offset(k as isize))
                                                    .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                                    j += 1;
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                    l += 1;
                                }
                            }
                            'port_c_scope_24334: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::atomnum {
                                    'port_c_scope_25469: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Norbperatom.offset(k as isize) {
                                            *(*weight.offset(k as isize)).offset(j as isize) =
                                                Complex(0.0f64, 0.0f64);
                                            j += 1;
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            crate::port_openmp::parallel(&|| {
                                // Original C1218 private bindings; the join precedes the original continuation.
                                let mut index_thread: ::core::ffi::c_int = 0;
                                let mut k: ::core::ffi::c_int = 0;
                                let mut MA: ::core::ffi::c_int = 0;
                                let mut GA_AN: ::core::ffi::c_int = 0;
                                let mut wan1: ::core::ffi::c_int = 0;
                                let mut TNO1: ::core::ffi::c_int = 0;
                                let mut h_AN: ::core::ffi::c_int = 0;
                                let mut Gh_AN: ::core::ffi::c_int = 0;
                                let mut Rn: ::core::ffi::c_int = 0;
                                let mut wan2: ::core::ffi::c_int = 0;
                                let mut TNO2: ::core::ffi::c_int = 0;
                                let mut ir: ::core::ffi::c_int = 0;
                                let mut r: [::core::ffi::c_double; 3] = [0.; 3];
                                let mut ii: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut MB: ::core::ffi::c_int = 0;
                                let mut mb: ::core::ffi::c_int = 0;
                                let mut r0x: ::core::ffi::c_int = 0;
                                let mut r0y: ::core::ffi::c_int = 0;
                                let mut r0z: ::core::ffi::c_int = 0;
                                let mut r0: [::core::ffi::c_double; 3] = [0.; 3];
                                let mut phase1: dcomplex = dcomplex { r: 0., i: 0. };
                                let mut phase2: dcomplex = dcomplex { r: 0., i: 0. };
                                let mut MO: ::core::ffi::c_int = 0;
                                let mut NO: ::core::ffi::c_int = 0;
                                let mut dtmp: dcomplex = dcomplex { r: 0., i: 0. };
                                crate::port_openmp::port_for_static(
                                    (0 as ::core::ffi::c_int) as ::core::ffi::c_long,
                                    (CGlobals::atomnum) as ::core::ffi::c_long,
                                    1,
                                    |port_first, port_last| 'port_c_scope_24335: {
                                        MA = port_first as ::core::ffi::c_int;
                                        while (MA as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_24741: {
                                                index_thread = omp_get_thread_num();
                                                k = *count_k4S.offset(MA as isize);
                                                GA_AN = *order_GA.offset(
                                                    (MA + 1 as ::core::ffi::c_int) as isize,
                                                );
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                TNO1 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                'port_c_scope_24747: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_24751: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(GA_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Rn = *(*CGlobals::ncn
                                                                .offset(GA_AN as isize))
                                                            .offset(h_AN as isize);
                                                            wan2 = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            TNO2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan2 as isize);
                                                            ir = *(*CGlobals::mapN2rn.offset(
                                                                MapR(
                                                                    *(*CGlobals::atv_ijk
                                                                        .offset(Rn as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                    *(*CGlobals::atv_ijk
                                                                        .offset(Rn as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                    *(*CGlobals::atv_ijk
                                                                        .offset(Rn as isize))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                )
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                (Gh_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            r[0 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::rlist
                                                                    .offset(ir as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                            r[1 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::rlist
                                                                    .offset(ir as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                            r[2 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::rlist
                                                                    .offset(ir as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                            phase2 = Cexp(Complex(
                                                        0.0f64,
                                                        dot(
                                                            K,
                                                            &raw mut r
                                                                as *mut ::core::ffi::c_double,
                                                        ),
                                                    ));
                                                            mb = *CGlobals::unfold_mapN2n.offset(
                                                                (Gh_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            'port_c_scope_24762: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii
                                                                    < *CGlobals::num_mapn2N
                                                                        .offset(mb as isize)
                                                                {
                                                                    'port_c_scope_24779: {
                                                                        MB = *(*CGlobals::mapn2N
                                                                            .offset(mb as isize))
                                                                        .offset(ii as isize);
                                                                        r0x = *(*(*CGlobals::tabr4RN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MB as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0y = *(*(*CGlobals::tabr4RN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MB as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0z = *(*(*CGlobals::tabr4RN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MB as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0[0 as ::core::ffi::c_int
                                                                    as usize] = r0x
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + r0y as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + r0z as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        r0[1 as ::core::ffi::c_int
                                                                    as usize] = r0x
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + r0y as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + r0z as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        r0[2 as ::core::ffi::c_int
                                                                    as usize] = r0x
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + r0y as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + r0z as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        phase1 = Cmul(
                                                                    phase2,
                                                                    Cexp(
                                                                        Complex(
                                                                            0.0f64,
                                                                            -dot(K, &raw mut r0 as *mut ::core::ffi::c_double),
                                                                        ),
                                                                    ),
                                                                );
                                                                        l = 0 as ::core::ffi::c_int;
                                                                        'port_c_scope_24789: {
                                                                            MO = 0 as ::core::ffi::c_int;
                                                                            while MO < TNO1 {
                                                                                'port_c_scope_24793: {
                                                                                    'port_c_scope_24794: {
                                                                                        NO = 0 as ::core::ffi::c_int;
                                                                                        while NO
                                                                                            < TNO2
                                                                                        {
                                                                                            'port_c_scope_24798: {
                                                                                                dtmp = Cmul(
                                                                                            Conjg(
                                                                                                *(*kj_v.offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                                    .offset(MO as isize),
                                                                                            ),
                                                                                            *(*kj_v.offset(MB as isize)).offset(NO as isize),
                                                                                        );
                                                                                                dtmp = RCmul(*S1.offset((k + l) as isize), dtmp);
                                                                                                dtmp = Cmul(
                                                                                            phase1,
                                                                                            dtmp,
                                                                                        );
                                                                                                *(*(*tmp_weight.offset(index_thread as isize))
                                                                                            .offset(MB as isize))
                                                                                            .offset(NO as isize) = Cadd(
                                                                                            *(*(*tmp_weight.offset(index_thread as isize))
                                                                                                .offset(MB as isize))
                                                                                                .offset(NO as isize),
                                                                                            dtmp,
                                                                                        );
                                                                                                l += 1;
                                                                                            }
                                                                                            NO += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                MO += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    ii += 1;
                                                                }
                                                            }
                                                            k = k + TNO1 * TNO2;
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                            MA += 1;
                                        }
                                    },
                                );
                            });
                            'port_c_scope_24336: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_24659: {
                                        'port_c_scope_24660: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::atomnum {
                                                'port_c_scope_24664: {
                                                    'port_c_scope_24665: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < *CGlobals::Norbperatom
                                                            .offset(j as isize)
                                                        {
                                                            'port_c_scope_24669: {
                                                                *(*weight.offset(j as isize))
                                                                    .offset(k as isize) = Cadd(
                                                                    *(*weight.offset(j as isize))
                                                                        .offset(k as isize),
                                                                    *(*(*tmp_weight
                                                                        .offset(l as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize),
                                                                );
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    l += 1;
                                }
                            }
                            let mut sumallorb: ::core::ffi::c_double = 0.0f64;
                            'port_c_scope_24338: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_24616: {
                                        'port_c_scope_24617: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::Norbperatom.offset(j as isize) {
                                                'port_c_scope_24621: {
                                                    sumallorb += (*(*weight.offset(j as isize))
                                                        .offset(k as isize))
                                                    .r;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            if spin == 0 as ::core::ffi::c_int {
                                'port_c_scope_24562: {
                                    fprintf(
                                        fp_EV,
                                        b"%f %f %10.7f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        kdis,
                                        kj_e * eV2Hartree,
                                        fabs(sumallorb) / coe,
                                    );
                                }
                            } else {
                                'port_c_scope_24563: {
                                    fprintf(
                                        fp_EV2,
                                        b"%f %f %10.7f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        kdis,
                                        kj_e * eV2Hartree,
                                        fabs(sumallorb) / coe,
                                    );
                                }
                            }
                            'port_c_scope_24340: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_24508: {
                                        'port_c_scope_24509: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::Norbperatom.offset(j as isize) {
                                                'port_c_scope_24513: {
                                                    if (*(*weight.offset(j as isize))
                                                        .offset(k as isize))
                                                    .r < 0.0f64
                                                    {
                                                        (*(*weight.offset(j as isize))
                                                            .offset(k as isize))
                                                        .r = 0.0f64;
                                                    }
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            if spin == 0 as ::core::ffi::c_int {
                                'port_c_scope_24468: {
                                    fprintf(
                                        fp_EV1,
                                        b"%f %f \0" as *const u8 as *const ::core::ffi::c_char,
                                        kdis,
                                        kj_e * eV2Hartree,
                                    );
                                }
                            } else {
                                'port_c_scope_24469: {
                                    fprintf(
                                        fp_EV3,
                                        b"%f %f \0" as *const u8 as *const ::core::ffi::c_char,
                                        kdis,
                                        kj_e * eV2Hartree,
                                    );
                                }
                            }
                            'port_c_scope_24342: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_24370: {
                                        if spin == 0 as ::core::ffi::c_int {
                                            'port_c_scope_24373: {
                                                'port_c_scope_24417: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < *CGlobals::Norbperatom
                                                        .offset(j as isize)
                                                    {
                                                        'port_c_scope_24421: {
                                                            fprintf(
                                                                fp_EV1,
                                                                b"%e \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                (*(*weight.offset(j as isize))
                                                                    .offset(k as isize))
                                                                .r / coe,
                                                            );
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_24374: {
                                                'port_c_scope_24375: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < *CGlobals::Norbperatom
                                                        .offset(j as isize)
                                                    {
                                                        'port_c_scope_24379: {
                                                            fprintf(
                                                                fp_EV3,
                                                                b"%e \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                (*(*weight.offset(j as isize))
                                                                    .offset(k as isize))
                                                                .r / coe,
                                                            );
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
                            if spin == 0 as ::core::ffi::c_int {
                                'port_c_scope_24345: {
                                    fprintf(
                                        fp_EV1,
                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            } else {
                                'port_c_scope_24346: {
                                    fprintf(
                                        fp_EV3,
                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                        iloop += 1;
                    }
                }
                free(array_spin as *mut ::core::ffi::c_void);
                free(array_i as *mut ::core::ffi::c_void);
                pk1 = k1;
                pk2 = k2;
                pk3 = k3;
            }
            kloop += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_24229: {
            if fp_EV0 != NULL.cast() {
                fclose(fp_EV0);
            }
        }
    }
    if fp_EV != NULL.cast() {
        'port_c_scope_24200: {
            fd = fileno(fp_EV);
            fsync(fd);
            fclose(fp_EV);
        }
    }
    if fp_EV1 != NULL.cast() {
        'port_c_scope_24171: {
            fd = fileno(fp_EV1);
            fsync(fd);
            fclose(fp_EV1);
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int && fp_EV2 != NULL.cast() {
        'port_c_scope_24135: {
            fd = fileno(fp_EV2);
            fsync(fd);
            fclose(fp_EV2);
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int && fp_EV3 != NULL.cast() {
        'port_c_scope_24097: {
            fd = fileno(fp_EV3);
            fsync(fd);
            fclose(fp_EV3);
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_23894: {
            if SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_23897: {
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b".unfold_totup\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                    );
                    Merge_unfolding_output(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        digit,
                        numprocs,
                    );
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b".unfold_orbup\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                    );
                    Merge_unfolding_output(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        digit,
                        numprocs,
                    );
                }
            } else if SpinP_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_23900: {
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b".unfold_totup\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                    );
                    Merge_unfolding_output(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        digit,
                        numprocs,
                    );
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b".unfold_orbup\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                    );
                    Merge_unfolding_output(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        digit,
                        numprocs,
                    );
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b".unfold_totdn\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                    );
                    Merge_unfolding_output(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        digit,
                        numprocs,
                    );
                    sprintf(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        b".unfold_orbdn\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fnjoint(
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                    );
                    Merge_unfolding_output(
                        &raw mut file_EV as *mut ::core::ffi::c_char,
                        digit,
                        numprocs,
                    );
                }
            }
        }
    }
    dtime(&raw mut Etime);
    free(K as *mut ::core::ffi::c_void);
    free(K2 as *mut ::core::ffi::c_void);
    free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
    free(a as *mut ::core::ffi::c_void);
    free(b as *mut ::core::ffi::c_void);
    free(c as *mut ::core::ffi::c_void);
    free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
    free(CGlobals::np as *mut ::core::ffi::c_void);
    free(CGlobals::mapN2rn as *mut ::core::ffi::c_void);
    free(CGlobals::num_mapn2N as *mut ::core::ffi::c_void);
    free(count_k4S as *mut ::core::ffi::c_void);
    'port_c_scope_22835: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            free(*CGlobals::mapn2N.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(CGlobals::mapn2N as *mut ::core::ffi::c_void);
    'port_c_scope_22837: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
    'port_c_scope_22839: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            free(*kj_v.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(kj_v as *mut ::core::ffi::c_void);
    'port_c_scope_22841: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_23696: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::atomnum {
                    free(*(*tmp_weight.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_22842: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            free(*tmp_weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(tmp_weight as *mut ::core::ffi::c_void);
    'port_c_scope_22844: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            free(*weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(weight as *mut ::core::ffi::c_void);
    'port_c_scope_22846: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            free(*CGlobals::Rlist.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::Rlist as *mut ::core::ffi::c_void);
    'port_c_scope_22848: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            free(*CGlobals::rlist.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::rlist as *mut ::core::ffi::c_void);
    'port_c_scope_22850: {
        i = 0 as ::core::ffi::c_int;
        while i < 21 as ::core::ffi::c_int {
            'port_c_scope_23545: {
                j = 0 as ::core::ffi::c_int;
                while j < 21 as ::core::ffi::c_int {
                    free(*(*CGlobals::_MapR.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_22851: {
        i = 0 as ::core::ffi::c_int;
        while i < 21 as ::core::ffi::c_int {
            free(*CGlobals::_MapR.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::_MapR as *mut ::core::ffi::c_void);
    'port_c_scope_22853: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            'port_c_scope_23480: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::atomnum {
                    free(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_22854: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            free(*CGlobals::tabr4RN.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::tabr4RN as *mut ::core::ffi::c_void);
    'port_c_scope_22856: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            'port_c_scope_23414: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::natom {
                    free(*(*CGlobals::rnmap.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_22857: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            free(*CGlobals::rnmap.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::rnmap as *mut ::core::ffi::c_void);
    'port_c_scope_22859: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*fracabc.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(fracabc as *mut ::core::ffi::c_void);
    free(CGlobals::Norbperatom as *mut ::core::ffi::c_void);
    'port_c_scope_22862: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
    'port_c_scope_22864: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            'port_c_scope_23296: {
                free(*CGlobals::unfold_kpoint_name.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint_name as *mut ::core::ffi::c_void);
    free(array_kloopi as *mut ::core::ffi::c_void);
    free(array_kloopj as *mut ::core::ffi::c_void);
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
    'port_c_scope_22878: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_23180: {
                free(*ko.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    free(koS as *mut ::core::ffi::c_void);
    'port_c_scope_22881: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_23140: {
                free(*EIGEN.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(EIGEN as *mut ::core::ffi::c_void);
    'port_c_scope_22883: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_23077: {
                'port_c_scope_23078: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_23093: {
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
    'port_c_scope_22885: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_23045: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_22888: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_22972: {
                'port_c_scope_22973: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_22989: {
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
    free(S1 as *mut ::core::ffi::c_void);
    'port_c_scope_22891: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_22931: {
                free(*H1.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(H1 as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    if myid == Host_ID {
        printf(
            b"<Unfolding calculations end, time=%7.5f (s)>\n\0" as *const u8
                as *const ::core::ffi::c_char,
            TEtime - TStime,
        );
    }
}
unsafe extern "C" fn Unfolding_Bands_NonCol(
    mut nkpoint: ::core::ffi::c_int,
    mut kpoint: *mut *mut ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut coe: ::core::ffi::c_double = 0.;
    let mut a: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut b: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut K: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut K2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut r: [::core::ffi::c_double; 3] = [0.; 3];
    let mut r0: [::core::ffi::c_double; 3] = [0.; 3];
    let mut kj_e: ::core::ffi::c_double = 0.;
    let mut pk1: ::core::ffi::c_double = 0.;
    let mut pk2: ::core::ffi::c_double = 0.;
    let mut pk3: ::core::ffi::c_double = 0.;
    let mut dis2pk: ::core::ffi::c_double = 0.;
    let mut kdis: ::core::ffi::c_double = 0.;
    let mut weight: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut tmp_weight: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut kj_v: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut kj_v1: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut fracabc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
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
    let mut wan1: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut ij: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut MaxN: ::core::ffi::c_int = 0;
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
    let mut EIGEN: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut koS: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut EV_cut0: ::core::ffi::c_double = 0.;
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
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
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_EV0: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_EV1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut digit: ::core::ffi::c_int = 0;
    let mut OMPID: ::core::ffi::c_int = 0;
    let mut Nthrds: ::core::ffi::c_int = 0;
    let mut Nprocs: ::core::ffi::c_int = 0;
    let mut index_thread: ::core::ffi::c_int = 0;
    let mut is1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut is12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ie12: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut stat_send: *mut MPI_Status = ::core::ptr::null_mut::<MPI_Status>();
    let mut request_send: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut request_recv: *mut MPI_Request = ::core::ptr::null_mut::<MPI_Request>();
    let mut boundary_id: ::core::ffi::c_int = 0;
    let mut kloopi: ::core::ffi::c_int = 0;
    let mut kloopj: ::core::ffi::c_int = 0;
    let mut array_kloopi: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut array_kloopj: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut iloop: ::core::ffi::c_int = 0;
    let mut total_iloop: ::core::ffi::c_int = 0;
    let mut iloop_start: ::core::ffi::c_int = 0;
    let mut iloop_end: ::core::ffi::c_int = 0;
    let mut array_i: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut count_k4S: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ir: ::core::ffi::c_int = 0;
    let mut MA: ::core::ffi::c_int = 0;
    let mut MB: ::core::ffi::c_int = 0;
    let mut MO: ::core::ffi::c_int = 0;
    let mut NO: ::core::ffi::c_int = 0;
    let mut mb: ::core::ffi::c_int = 0;
    let mut irn: ::core::ffi::c_int = 0;
    let mut dtmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut r0x: ::core::ffi::c_int = 0;
    let mut r0y: ::core::ffi::c_int = 0;
    let mut r0z: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_49241: {
            printf(
                b"\n*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"                 Unfolding of Bands \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    dtime(&raw mut TStime);
    update_mapN2n(CGlobals::unfold_mapN2n);
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_35875: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_49197: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = 2 as ::core::ffi::c_int * n + 2 as ::core::ffi::c_int;
    getnorbperatom();
    CGlobals::exitcode = 0 as ::core::ffi::c_int;
    buildMapRlist();
    if CGlobals::exitcode == 1 as ::core::ffi::c_int {
        'port_c_scope_49097: {
            'port_c_scope_49098: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
            'port_c_scope_49102: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
            return;
        }
    }
    a = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    b = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    c = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    *a.offset(0 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *a.offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *a.offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(0 as ::core::ffi::c_int as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    *b.offset(0 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(1 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *b.offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(1 as ::core::ffi::c_int as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *b.offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(1 as ::core::ffi::c_int as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    *c.offset(0 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(2 as ::core::ffi::c_int as isize))
    .offset(0 as ::core::ffi::c_int as isize);
    *c.offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(2 as ::core::ffi::c_int as isize))
    .offset(1 as ::core::ffi::c_int as isize);
    *c.offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::unfold_abc
        .offset(2 as ::core::ffi::c_int as isize))
    .offset(2 as ::core::ffi::c_int as isize);
    buildtabr4RN(a, b, c, CGlobals::unfold_origin, CGlobals::unfold_mapN2n);
    if CGlobals::exitcode == 1 as ::core::ffi::c_int {
        'port_c_scope_48831: {
            'port_c_scope_48832: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
            'port_c_scope_48836: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
            free(a as *mut ::core::ffi::c_void);
            free(b as *mut ::core::ffi::c_void);
            free(c as *mut ::core::ffi::c_void);
            return;
        }
    }
    if myid == Host_ID && (1 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_48676: {
            printf(
                b"Reference origin is set to (%f %f %f) (Bohr)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                *CGlobals::unfold_origin.offset(0 as ::core::ffi::c_int as isize),
                *CGlobals::unfold_origin.offset(1 as ::core::ffi::c_int as isize),
                *CGlobals::unfold_origin.offset(2 as ::core::ffi::c_int as isize),
            );
            printf(
                b"Supercell_lattice_vector atom Reference_lattice_vector atom\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            'port_c_scope_48679: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR {
                    'port_c_scope_48695: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::atomnum {
                            printf(
                                b"(%i %i %i) %i <==> (%i %i %i) %i\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                *(*CGlobals::Rlist.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*CGlobals::Rlist.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*CGlobals::Rlist.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                j + 1 as ::core::ffi::c_int,
                                *(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                *CGlobals::unfold_mapN2n.offset(j as isize),
                            );
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            fflush(CGlobals::stdout);
        }
    }
    coe = CGlobals::Cell_Volume / volume(a, b, c);
    fracabc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_35898: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            let fresh33 = &raw mut *fracabc.offset(i as isize);
            *fresh33 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut ::core::ffi::c_double;
            i += 1;
        }
    }
    abc_by_ABC(fracabc);
    determine_kpts(nkpoint, kpoint);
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
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    H = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_35910: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_48475: {
                let fresh34 = &raw mut *H.offset(j as isize);
                *fresh34 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    S = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_35912: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_48436: {
                let fresh35 = &raw mut *S.offset(i as isize);
                *fresh35 = malloc(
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
    'port_c_scope_35915: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_48386: {
                let fresh36 = &raw mut *C.offset(j as isize);
                *fresh36 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    Ctmp = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_35917: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_48347: {
                let fresh37 = &raw mut *Ctmp.offset(j as isize);
                *fresh37 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut ::core::ffi::c_double;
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
        'port_c_scope_48097: {
            av_num = n as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_48166: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_48188: {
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
        'port_c_scope_48098: {
            'port_c_scope_48099: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_48134: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_48100: {
                ID = n;
                while ID < numprocs {
                    'port_c_scope_48104: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_35928: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_48055: {
                *is12.offset(ID as isize) =
                    2 as ::core::ffi::c_int * *is1.offset(ID as isize) - 1 as ::core::ffi::c_int;
                *ie12.offset(ID as isize) = 2 as ::core::ffi::c_int * *ie1.offset(ID as isize);
            }
            ID += 1;
        }
    }
    MaxN = 2 as ::core::ffi::c_int * n;
    if numprocs <= MaxN {
        'port_c_scope_47896: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_47966: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_47988: {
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
        'port_c_scope_47897: {
            'port_c_scope_47898: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_47934: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_47899: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_47903: {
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
        'port_c_scope_47576: {}
    } else {
        'port_c_scope_47577: {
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
    count_k4S = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut ::core::ffi::c_int;
    k = 0 as ::core::ffi::c_int;
    'port_c_scope_35948: {
        MA = 0 as ::core::ffi::c_int;
        while MA < CGlobals::atomnum {
            'port_c_scope_47455: {
                *count_k4S.offset(MA as isize) = k;
                GA_AN = *order_GA.offset((MA + 1 as ::core::ffi::c_int) as isize);
                wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                'port_c_scope_47460: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_47464: {
                            Gh_AN = *(*CGlobals::natn.offset(GA_AN as isize)).offset(h_AN as isize);
                            wan2 = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            TNO2 = *CGlobals::Spe_Total_CNO.offset(wan2 as isize);
                            k = k + TNO1 * TNO2;
                        }
                        h_AN += 1;
                    }
                }
            }
            MA += 1;
        }
    }
    dtime(&raw mut SiloopTime);
    K = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    K2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    {
        // Original shared locals written by C1876: same-name raw views of their storage.
        let Nthrds = &raw mut Nthrds;
        crate::port_openmp::parallel(&|| {
            // Original C1876 private bindings; the join precedes the original continuation.

            'port_c_scope_35952: {
                // Original C1878-C1878 race on shared Nthrds: only these original statements are serialized.
                crate::port_openmp::port_critical(|| {
                    (*Nthrds) = omp_get_num_threads();
                });
            }
        });
    }
    tmp_weight = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(Nthrds as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_35954: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_47347: {
                let fresh38 = &raw mut *tmp_weight.offset(i as isize);
                *fresh38 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::atomnum as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_47349: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum {
                        'port_c_scope_47353: {
                            let fresh39 =
                                &raw mut *(*tmp_weight.offset(i as isize)).offset(j as isize);
                            *fresh39 =
                                malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                                    *CGlobals::Norbperatom.offset(j as isize) as size_t,
                                )) as *mut dcomplex;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    weight = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_35956: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            let fresh40 = &raw mut *weight.offset(i as isize);
            *fresh40 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(*CGlobals::Norbperatom.offset(i as isize) as size_t),
            ) as *mut dcomplex;
            i += 1;
        }
    }
    kj_v = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_35958: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            let fresh41 = &raw mut *kj_v.offset(j as isize);
            *fresh41 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(*CGlobals::Norbperatom.offset(j as isize) as size_t),
            ) as *mut dcomplex;
            j += 1;
        }
    }
    kj_v1 = malloc(
        (::core::mem::size_of::<*mut dcomplex>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut dcomplex;
    'port_c_scope_35960: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            let fresh42 = &raw mut *kj_v1.offset(j as isize);
            *fresh42 = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(*CGlobals::Norbperatom.offset(j as isize) as size_t),
            ) as *mut dcomplex;
            j += 1;
        }
    }
    Name_Angular[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"s          \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"px         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"py         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"pz         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"d3z^2-r^2  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"dx^2-y^2   \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"dxy        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"dxz        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"dyz        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"f5z^2-3r^2 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"f5xz^2-xr^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"f5yz^2-yr^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"fzx^2-zy^2 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"fxyz       \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        b"fx^3-3*xy^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
        b"f3yx^2-y^3 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"g1         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"g2         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"g3         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"g4         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"g5         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        b"g6         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
        b"g7         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
        b"g8         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][8 as ::core::ffi::c_int as usize] =
        b"g9         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[0 as ::core::ffi::c_int as usize] =
        b"0\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[1 as ::core::ffi::c_int as usize] =
        b"1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[2 as ::core::ffi::c_int as usize] =
        b"2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[3 as ::core::ffi::c_int as usize] =
        b"3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[4 as ::core::ffi::c_int as usize] =
        b"4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Multiple[5 as ::core::ffi::c_int as usize] =
        b"5\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    if myid == Host_ID {
        'port_c_scope_46208: {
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
                'port_c_scope_46213: {
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
                        b"          Unfolding calculation for band structure         \n\0"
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
                    fprintf(
                        fp_EV,
                        b"                                                                          \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" Origin of the Reference cell is set to (%f %f %f) (Bohr).\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        *CGlobals::unfold_origin.offset(0 as ::core::ffi::c_int as isize),
                        *CGlobals::unfold_origin.offset(1 as ::core::ffi::c_int as isize),
                        *CGlobals::unfold_origin.offset(2 as ::core::ffi::c_int as isize),
                    );
                    fprintf(
                        fp_EV,
                        b" Unfolded weights at specified k points are stored in System.Name.unfold_totup(dn).\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" Individual orbital weights are stored in System.Name.unfold_orbup(dn).\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" The format is: k_dis(Bohr^{-1})  energy(eV)  weight.\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b" The sequence for the orbital weights in System.Name.unfold_orbup(dn) is given below.\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    i1 = 1 as ::core::ffi::c_int;
                    'port_c_scope_46241: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_46591: {
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                'port_c_scope_46593: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= Supported_MaxL {
                                        'port_c_scope_46597: {
                                            'port_c_scope_46598: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan1 as isize))
                                                    .offset(l as isize)
                                                {
                                                    'port_c_scope_46602: {
                                                        'port_c_scope_46603: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < 2 as ::core::ffi::c_int * l
                                                                + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_46607: {
                                                                    fprintf(
                                                                        fp_EV,
                                                                        b"  %4d \0" as *const u8 as *const ::core::ffi::c_char,
                                                                        i1,
                                                                    );
                                                                    if l == 0 as ::core::ffi::c_int
                                                                        && mul == 0
                                                                            as ::core::ffi::c_int
                                                                        && m == 0
                                                                            as ::core::ffi::c_int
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
                    fflush(CGlobals::stdout);
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fprintf(
                        fp_EV,
                        b"\n  The total number of calculated k points is %i.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::totnkpts,
                    );
                    fprintf(
                        fp_EV,
                        b"  The number of calculated k points on each path is \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"  For each path: (\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_46247: {
                        i = 0 as ::core::ffi::c_int;
                        while i < nkpoint {
                            'port_c_scope_46530: {
                                fprintf(
                                    fp_EV,
                                    b" %i\0" as *const u8 as *const ::core::ffi::c_char,
                                    *CGlobals::np.offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp_EV,
                        b" )\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp_EV,
                        b"                 ka         kb         kc\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    kloop = 0 as ::core::ffi::c_int;
                    'port_c_scope_46252: {
                        i = 0 as ::core::ffi::c_int;
                        while i < nkpoint {
                            'port_c_scope_46270: {
                                'port_c_scope_46271: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < *CGlobals::np.offset(i as isize) {
                                        'port_c_scope_46275: {
                                            kloop += 1;
                                            if *CGlobals::np.offset(i as isize)
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_46279: {
                                                    fprintf(
                                                        fp_EV,
                                                        b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        kloop,
                                                        CGlobals::totnkpts,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ),
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ),
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ),
                                                    );
                                                    fflush(CGlobals::stdout);
                                                }
                                            } else {
                                                'port_c_scope_46280: {
                                                    fprintf(
                                                        fp_EV,
                                                        b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        kloop,
                                                        CGlobals::totnkpts,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ) + j as ::core::ffi::c_double
                                                            * (*(*kpoint.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ) - *(*kpoint.offset(i as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            / *CGlobals::np.offset(i as isize)
                                                                as ::core::ffi::c_double,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ) + j as ::core::ffi::c_double
                                                            * (*(*kpoint.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ) - *(*kpoint.offset(i as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            / *CGlobals::np.offset(i as isize)
                                                                as ::core::ffi::c_double,
                                                        *(*kpoint.offset(i as isize)).offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ) + j as ::core::ffi::c_double
                                                            * (*(*kpoint.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ) - *(*kpoint.offset(i as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            / *CGlobals::np.offset(i as isize)
                                                                as ::core::ffi::c_double,
                                                    );
                                                    fflush(CGlobals::stdout);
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
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fclose(fp_EV);
                }
            } else {
                'port_c_scope_46214: {
                    printf(
                        b"Failure of saving the EV file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV);
                }
            }
        }
    }
    sprintf(
        &raw mut file_EV as *mut ::core::ffi::c_char,
        b".unfold_tot_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        digit,
        myid,
    );
    fnjoint(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file_EV as *mut ::core::ffi::c_char,
    );
    fp_EV = fopen(
        &raw mut file_EV as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_EV == NULL.cast() {
        'port_c_scope_46158: {
            printf(
                b"Failure of saving the System.Name.unfold_totup file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fclose(fp_EV);
        }
    }
    sprintf(
        &raw mut file_EV as *mut ::core::ffi::c_char,
        b".unfold_orb_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
        digit,
        myid,
    );
    fnjoint(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        &raw mut file_EV as *mut ::core::ffi::c_char,
    );
    fp_EV1 = fopen(
        &raw mut file_EV as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_EV1 == NULL.cast() {
        'port_c_scope_46107: {
            printf(
                b"Failure of saving the System.Name.unfold_orbup file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fclose(fp_EV1);
        }
    }
    let mut kpt0: ::core::ffi::c_double = 0.;
    let mut kpt1: ::core::ffi::c_double = 0.;
    let mut kpt2: ::core::ffi::c_double = 0.;
    if myid == Host_ID {
        'port_c_scope_43565: {
            strcpy(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_plotexample\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            fp_EV0 = fopen(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp_EV0 == NULL.cast() {
                'port_c_scope_46058: {
                    printf(
                        b"Failure of saving the System.Name.unfold_plotexample file.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV0);
                }
            }
            fprintf(
                fp_EV0,
                b"set yrange [%f:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::unfold_lbound * eV2Hartree,
                CGlobals::unfold_ubound * eV2Hartree,
            );
            fprintf(
                fp_EV0,
                b"set ylabel 'Energy (eV)'\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_EV0,
                b"set xtics(\0" as *const u8 as *const ::core::ffi::c_char,
            );
            pk1 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk2 = -coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk3 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize));
            kdis = 0.0f64;
            'port_c_scope_43577: {
                kloopi = 0 as ::core::ffi::c_int;
                while kloopi < nkpoint {
                    'port_c_scope_44822: {
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                        k1 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k2 = -coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k3 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize));
                        *K.offset(0 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize];
                        *K.offset(1 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize];
                        *K.offset(2 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize];
                        *K2.offset(0 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize];
                        *K2.offset(1 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize];
                        *K2.offset(2 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize];
                        dis2pk = distwovec(K, K2);
                        kdis += dis2pk;
                        if kloopi == nkpoint - 1 as ::core::ffi::c_int {
                            fprintf(
                                fp_EV0,
                                b"'%s' %f)\n\0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::unfold_kpoint_name.offset(kloopi as isize),
                                kdis,
                            );
                        } else {
                            fprintf(
                                fp_EV0,
                                b"'%s' %f,\0" as *const u8 as *const ::core::ffi::c_char,
                                *CGlobals::unfold_kpoint_name.offset(kloopi as isize),
                                kdis,
                            );
                        }
                        pk1 = k1;
                        pk2 = k2;
                        pk3 = k3;
                    }
                    kloopi += 1;
                }
            }
            pk1 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk2 = -coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize));
            pk3 = coe
                * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize))
                - coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                + coe
                    * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize));
            fprintf(
                fp_EV0,
                b"set xrange [0:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                kdis,
            );
            fprintf(
                fp_EV0,
                b"set arrow nohead from 0,0 to %f,0\n\0" as *const u8 as *const ::core::ffi::c_char,
                kdis,
            );
            kdis = 0.0f64;
            'port_c_scope_43584: {
                kloopi = 1 as ::core::ffi::c_int;
                while kloopi < nkpoint - 1 as ::core::ffi::c_int {
                    'port_c_scope_43606: {
                        fprintf(
                            fp_EV0,
                            b"set arrow nohead from \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                        k1 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k2 = -coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize));
                        k3 = coe
                            * kpt0
                            * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                            - coe
                                * kpt1
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                            + coe
                                * kpt2
                                * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                    * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize));
                        *K.offset(0 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize];
                        *K.offset(1 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize];
                        *K.offset(2 as ::core::ffi::c_int as isize) = k1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize];
                        *K2.offset(0 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize];
                        *K2.offset(1 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize];
                        *K2.offset(2 as ::core::ffi::c_int as isize) = pk1
                            * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            + pk2
                                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                            + pk3
                                * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize];
                        dis2pk = distwovec(K, K2);
                        kdis += dis2pk;
                        fprintf(
                            fp_EV0,
                            b"%f,%f to %f,%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            kdis,
                            CGlobals::unfold_lbound * eV2Hartree,
                            kdis,
                            CGlobals::unfold_ubound * eV2Hartree,
                        );
                        pk1 = k1;
                        pk2 = k2;
                        pk3 = k3;
                    }
                    kloopi += 1;
                }
            }
            fprintf(
                fp_EV0,
                b"set style circle radius 0\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp_EV0,
                b"plot '%s.unfold_tot' using 1:2:($3)*0.05 notitle with circles lc rgb 'red'\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
        }
    }
    pk1 = coe
        * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize))
        - coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
        + coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(3 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize));
    pk2 = -coe
        * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize))
        + coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
        - coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(3 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize));
    pk3 = coe
        * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
        * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize))
        - coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
        + coe
            * *(*kpoint.offset(0 as ::core::ffi::c_int as isize))
                .offset(3 as ::core::ffi::c_int as isize)
            * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                    * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize));
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_43059: {
            printf(
                b" The number of selected k points is %i.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::totnkpts,
            );
            printf(b" For each path: (\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_43062: {
                i = 0 as ::core::ffi::c_int;
                while i < nkpoint {
                    'port_c_scope_43078: {
                        printf(
                            b" %i\0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::np.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            printf(b" )\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"                 ka         kb         kc\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    fflush(CGlobals::stdout);
    array_kloopi = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::totnkpts + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    array_kloopj = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::totnkpts + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    kloopi = 0 as ::core::ffi::c_int;
    kloopj = 0 as ::core::ffi::c_int;
    'port_c_scope_36012: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_42971: {
                *array_kloopi.offset(kloop as isize) = kloopi;
                *array_kloopj.offset(kloop as isize) = kloopj;
                kloopj += 1;
                if kloopj == *CGlobals::np.offset(kloopi as isize) {
                    'port_c_scope_42977: {
                        kloopi += 1;
                        kloopj = 0 as ::core::ffi::c_int;
                    }
                }
            }
            kloop += 1;
        }
    }
    kdis = 0.0f64;
    'port_c_scope_36014: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_37164: {
                kloopi = *array_kloopi.offset(kloop as isize);
                kloopj = *array_kloopj.offset(kloop as isize);
                if *CGlobals::np.offset(kloopi as isize) == 1 as ::core::ffi::c_int {
                    'port_c_scope_42753: {
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                    }
                } else {
                    'port_c_scope_42754: {
                        kpt0 = *(*kpoint.offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            + kloopj as ::core::ffi::c_double
                                * (*(*kpoint.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*kpoint.offset(kloopi as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                / *CGlobals::np.offset(kloopi as isize) as ::core::ffi::c_double;
                        kpt1 = *(*kpoint.offset(kloopi as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            + kloopj as ::core::ffi::c_double
                                * (*(*kpoint.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    - *(*kpoint.offset(kloopi as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                / *CGlobals::np.offset(kloopi as isize) as ::core::ffi::c_double;
                        kpt2 = *(*kpoint.offset(kloopi as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            + kloopj as ::core::ffi::c_double
                                * (*(*kpoint.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                    - *(*kpoint.offset(kloopi as isize))
                                        .offset(3 as ::core::ffi::c_int as isize))
                                / *CGlobals::np.offset(kloopi as isize) as ::core::ffi::c_double;
                    }
                }
                if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                    'port_c_scope_42698: {
                        if kloop == CGlobals::totnkpts {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                kpt0,
                                kpt1,
                                kpt2,
                            );
                        } else {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                kpt0,
                                kpt1,
                                kpt2,
                            );
                        }
                        fflush(CGlobals::stdout);
                    }
                }
                k1 = coe
                    * kpt0
                    * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                    - coe
                        * kpt1
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                    + coe
                        * kpt2
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize));
                k2 = -coe
                    * kpt0
                    * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                    + coe
                        * kpt1
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                    - coe
                        * kpt2
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize));
                k3 = coe
                    * kpt0
                    * (*(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                        .offset(0 as ::core::ffi::c_int as isize)
                        * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                    - coe
                        * kpt1
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                    + coe
                        * kpt2
                        * (*(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            * *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                            - *(*fracabc.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                * *(*fracabc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize));
                'port_c_scope_37172: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_42265: {
                            'port_c_scope_42266: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_42270: {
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
                'port_c_scope_37173: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_42220: {
                            'port_c_scope_42221: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_42225: {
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
                    'port_c_scope_41144: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_41706: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_41710: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_41715: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_41719: {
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
                                                'port_c_scope_41731: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_41735: {
                                                            'port_c_scope_41736: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_41740: {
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
                    'port_c_scope_41145: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_41147: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_41151: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_41156: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_41160: {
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
                                                'port_c_scope_41172: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_41176: {
                                                            'port_c_scope_41177: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_41181: {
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
                'port_c_scope_37175: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_41062: {
                            'port_c_scope_41063: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_41067: {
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
                'port_c_scope_37177: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_41019: {
                            if *koS.offset(l as isize) < 1.0e-10f64 {
                                *koS.offset(l as isize) = 1.0e-10f64;
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_37178: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        *koS.offset(l as isize) = 1.0f64 / sqrt(*koS.offset(l as isize));
                        l += 1;
                    }
                }
                crate::port_openmp::parallel(&|| {
                    // Original C2385 private bindings; the join precedes the original continuation.
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    crate::port_openmp::port_for_static(
                        (1 as ::core::ffi::c_int) as ::core::ffi::c_long,
                        (n) as ::core::ffi::c_long + 1,
                        1,
                        |port_first, port_last| 'port_c_scope_37179: {
                            i1 = port_first as ::core::ffi::c_int;
                            while (i1 as ::core::ffi::c_long) < port_last {
                                'port_c_scope_40905: {
                                    'port_c_scope_40906: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_40910: {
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
                'port_c_scope_37180: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_40825: {
                            'port_c_scope_40826: {
                                j1 = i1 + 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_40830: {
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
                    // Original C2414 private bindings; the join precedes the original continuation.
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    'port_c_scope_37181: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_40460: {
                            i1 = 1 as ::core::ffi::c_int + OMPID;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_40464: {
                                    'port_c_scope_40465: {
                                        j1 = *is1.offset(myid as isize);
                                        while j1 <= *ie1.offset(myid as isize) {
                                            'port_c_scope_40469: {
                                                let mut sum_r0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r1: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i1: ::core::ffi::c_double = 0.0f64;
                                                'port_c_scope_40474: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_40554: {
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
                    // Original C2453 private bindings; the join precedes the original continuation.
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut jj1: ::core::ffi::c_int = 0;
                    let mut jj2: ::core::ffi::c_int = 0;
                    'port_c_scope_37182: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_39787: {
                            j1 = *is1.offset(myid as isize) + OMPID;
                            while j1 <= *ie1.offset(myid as isize) {
                                'port_c_scope_39791: {
                                    'port_c_scope_39792: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_39796: {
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
                                                'port_c_scope_39807: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_39965: {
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
                    // Original shared locals written by C2519: same-name raw views of their storage.
                    let j1 = &raw mut j1;
                    crate::port_openmp::parallel(&|| {
                        // Original C2519 private bindings; the join precedes the original continuation.
                        let mut i1: ::core::ffi::c_int = 0;
                        crate::port_openmp::port_for_static(
                            (1 as ::core::ffi::c_int) as ::core::ffi::c_long,
                            (2 as ::core::ffi::c_int * n) as ::core::ffi::c_long + 1,
                            1,
                            |port_first, port_last| {
                                'port_c_scope_37184: {
                                    i1 = port_first as ::core::ffi::c_int;
                                    while (i1 as ::core::ffi::c_long) < port_last {
                                        'port_c_scope_39687: {
                                            // Original C2522-C2525 race on shared j1: only these original statements are serialized.
                                            crate::port_openmp::port_critical(
                                                || 'port_c_scope_39688: {
                                                    (*j1) = 1 as ::core::ffi::c_int;
                                                    while (*j1) <= 2 as ::core::ffi::c_int * n {
                                                        'port_c_scope_39692: {
                                                            (*(*C.offset((*j1) as isize))
                                                                .offset(i1 as isize))
                                                            .r = (*(*H.offset(i1 as isize))
                                                                .offset((*j1) as isize))
                                                            .r;
                                                            (*(*C.offset((*j1) as isize))
                                                                .offset(i1 as isize))
                                                            .i = (*(*H.offset(i1 as isize))
                                                                .offset((*j1) as isize))
                                                            .i;
                                                        }
                                                        (*j1) += 1;
                                                    }
                                                },
                                            );
                                        }
                                        i1 += 1;
                                    }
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
                'port_c_scope_37186: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= MaxN {
                        'port_c_scope_39645: {
                            *EIGEN.offset(i1 as isize) = *ko.offset(i1 as isize);
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_37187: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_39588: {
                            'port_c_scope_39589: {
                                j1 = *is2.offset(myid as isize);
                                while j1 <= *ie2.offset(myid as isize) {
                                    'port_c_scope_39593: {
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
                'port_c_scope_37188: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_39506: {
                            'port_c_scope_39507: {
                                j1 = i1 + 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_39511: {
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
                    // Original C2560 private bindings; the join precedes the original continuation.
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut l1: ::core::ffi::c_int = 0;
                    'port_c_scope_37189: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_39147: {
                            j1 = *is2.offset(myid as isize) + OMPID;
                            while j1 <= *ie2.offset(myid as isize) {
                                'port_c_scope_39151: {
                                    'port_c_scope_39152: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_39156: {
                                                let mut sum_r0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r1: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i1: ::core::ffi::c_double = 0.0f64;
                                                l1 = 0 as ::core::ffi::c_int;
                                                'port_c_scope_39162: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_39237: {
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
                MPI_Barrier(CGlobals::mpi_comm_level1);
                *K.offset(0 as ::core::ffi::c_int as isize) = k1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
                *K.offset(1 as ::core::ffi::c_int as isize) = k1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
                *K.offset(2 as ::core::ffi::c_int as isize) = k1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + k2 * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + k3 * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
                *K2.offset(0 as ::core::ffi::c_int as isize) = pk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + pk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + pk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *K2.offset(1 as ::core::ffi::c_int as isize) = pk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + pk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + pk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *K2.offset(2 as ::core::ffi::c_int as isize) = pk1
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + pk2
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + pk3
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                dis2pk = distwovec(K, K2);
                kdis += dis2pk;
                iloop = 0 as ::core::ffi::c_int;
                'port_c_scope_37201: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_38810: {
                            if *EIGEN.offset(i as isize) - CGlobals::ChemP
                                <= CGlobals::unfold_ubound
                                && *EIGEN.offset(i as isize) - CGlobals::ChemP
                                    >= CGlobals::unfold_lbound
                            {
                                'port_c_scope_38813: {
                                    iloop += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                total_iloop = iloop;
                array_i = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(total_iloop as size_t),
                ) as *mut ::core::ffi::c_int;
                iloop = 0 as ::core::ffi::c_int;
                'port_c_scope_37205: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_38735: {
                            if *EIGEN.offset(i as isize) - CGlobals::ChemP
                                <= CGlobals::unfold_ubound
                                && *EIGEN.offset(i as isize) - CGlobals::ChemP
                                    >= CGlobals::unfold_lbound
                            {
                                'port_c_scope_38738: {
                                    *array_i.offset(iloop as isize) = i;
                                    iloop += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if numprocs > total_iloop {
                    'port_c_scope_38615: {
                        if myid < total_iloop {
                            'port_c_scope_38703: {
                                iloop_start = myid;
                                iloop_end = iloop_start;
                            }
                        } else {
                            'port_c_scope_38704: {
                                iloop_start = 0 as ::core::ffi::c_int;
                                iloop_end = -(1 as ::core::ffi::c_int);
                            }
                        }
                    }
                } else {
                    'port_c_scope_38616: {
                        boundary_id = total_iloop % numprocs;
                        if myid < boundary_id {
                            'port_c_scope_38620: {
                                iloop_start =
                                    myid * (total_iloop / numprocs + 1 as ::core::ffi::c_int);
                                iloop_end = iloop_start + total_iloop / numprocs;
                            }
                        } else {
                            'port_c_scope_38621: {
                                iloop_start = boundary_id
                                    * (total_iloop / numprocs + 1 as ::core::ffi::c_int)
                                    + (myid - boundary_id) * (total_iloop / numprocs);
                                iloop_end =
                                    iloop_start + total_iloop / numprocs - 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                'port_c_scope_37207: {
                    iloop = iloop_start;
                    while iloop <= iloop_end {
                        'port_c_scope_37246: {
                            i = *array_i.offset(iloop as isize);
                            kj_e = *EIGEN.offset(i as isize) - CGlobals::ChemP;
                            i1 = 1 as ::core::ffi::c_int;
                            let mut iorb: ::core::ffi::c_int = 0;
                            'port_c_scope_37251: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_38412: {
                                        iorb = 0 as ::core::ffi::c_int;
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        'port_c_scope_38415: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l <= Supported_MaxL {
                                                'port_c_scope_38419: {
                                                    'port_c_scope_38420: {
                                                        mul = 0 as ::core::ffi::c_int;
                                                        while mul
                                                            < *(*CGlobals::Spe_Num_CBasis
                                                                .offset(wan1 as isize))
                                                            .offset(l as isize)
                                                        {
                                                            'port_c_scope_38424: {
                                                                'port_c_scope_38425: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < 2
                                                                        as ::core::ffi::c_int
                                                                        * l
                                                                        + 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_38429: {
                                                                            *(*kj_v.offset((Gc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(iorb as isize) = Complex(
                                                                                (*(*C.offset(i as isize)).offset(i1 as isize)).r,
                                                                                (*(*C.offset(i as isize)).offset(i1 as isize)).i,
                                                                            );
                                                                            *(*kj_v1.offset((Gc_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(iorb as isize) = Complex(
                                                                                (*(*C.offset(i as isize)).offset((i1 + n) as isize)).r,
                                                                                (*(*C.offset(i as isize)).offset((i1 + n) as isize)).i,
                                                                            );
                                                                            i1 += 1;
                                                                            iorb += 1;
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
                            'port_c_scope_37252: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_38353: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::atomnum {
                                            'port_c_scope_38357: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < *CGlobals::Norbperatom.offset(k as isize)
                                                {
                                                    *(*(*tmp_weight.offset(l as isize))
                                                        .offset(k as isize))
                                                    .offset(j as isize) = Complex(0.0f64, 0.0f64);
                                                    j += 1;
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                    l += 1;
                                }
                            }
                            'port_c_scope_37253: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::atomnum {
                                    'port_c_scope_38310: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *CGlobals::Norbperatom.offset(k as isize) {
                                            *(*weight.offset(k as isize)).offset(j as isize) =
                                                Complex(0.0f64, 0.0f64);
                                            j += 1;
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            crate::port_openmp::parallel(&|| {
                                // Original C2713 private bindings; the join precedes the original continuation.
                                let mut index_thread: ::core::ffi::c_int = 0;
                                let mut k: ::core::ffi::c_int = 0;
                                let mut MA: ::core::ffi::c_int = 0;
                                let mut GA_AN: ::core::ffi::c_int = 0;
                                let mut wan1: ::core::ffi::c_int = 0;
                                let mut TNO1: ::core::ffi::c_int = 0;
                                let mut h_AN: ::core::ffi::c_int = 0;
                                let mut Gh_AN: ::core::ffi::c_int = 0;
                                let mut Rn: ::core::ffi::c_int = 0;
                                let mut wan2: ::core::ffi::c_int = 0;
                                let mut TNO2: ::core::ffi::c_int = 0;
                                let mut ir: ::core::ffi::c_int = 0;
                                let mut r: [::core::ffi::c_double; 3] = [0.; 3];
                                let mut ii: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut MB: ::core::ffi::c_int = 0;
                                let mut mb: ::core::ffi::c_int = 0;
                                let mut r0x: ::core::ffi::c_int = 0;
                                let mut r0y: ::core::ffi::c_int = 0;
                                let mut r0z: ::core::ffi::c_int = 0;
                                let mut r0: [::core::ffi::c_double; 3] = [0.; 3];
                                let mut phase1: dcomplex = dcomplex { r: 0., i: 0. };
                                let mut phase2: dcomplex = dcomplex { r: 0., i: 0. };
                                let mut MO: ::core::ffi::c_int = 0;
                                let mut NO: ::core::ffi::c_int = 0;
                                let mut dtmp: dcomplex = dcomplex { r: 0., i: 0. };
                                let mut dtmp1: dcomplex = dcomplex { r: 0., i: 0. };
                                crate::port_openmp::port_for_static(
                                    (0 as ::core::ffi::c_int) as ::core::ffi::c_long,
                                    (CGlobals::atomnum) as ::core::ffi::c_long,
                                    1,
                                    |port_first, port_last| 'port_c_scope_37254: {
                                        MA = port_first as ::core::ffi::c_int;
                                        while (MA as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_37544: {
                                                index_thread = omp_get_thread_num();
                                                k = *count_k4S.offset(MA as isize);
                                                GA_AN = *order_GA.offset(
                                                    (MA + 1 as ::core::ffi::c_int) as isize,
                                                );
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                TNO1 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                'port_c_scope_37550: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_37554: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(GA_AN as isize))
                                                            .offset(h_AN as isize);
                                                            Rn = *(*CGlobals::ncn
                                                                .offset(GA_AN as isize))
                                                            .offset(h_AN as isize);
                                                            wan2 = *CGlobals::WhatSpecies
                                                                .offset(Gh_AN as isize);
                                                            TNO2 = *CGlobals::Spe_Total_CNO
                                                                .offset(wan2 as isize);
                                                            ir = *(*CGlobals::mapN2rn.offset(
                                                                MapR(
                                                                    *(*CGlobals::atv_ijk
                                                                        .offset(Rn as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                    *(*CGlobals::atv_ijk
                                                                        .offset(Rn as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                    *(*CGlobals::atv_ijk
                                                                        .offset(Rn as isize))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ),
                                                                )
                                                                    as isize,
                                                            ))
                                                            .offset(
                                                                (Gh_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            r[0 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::rlist
                                                                    .offset(ir as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                            r[1 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::rlist
                                                                    .offset(ir as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                            r[2 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::rlist
                                                                    .offset(ir as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *(*CGlobals::rlist
                                                                        .offset(ir as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                            phase2 = Cexp(Complex(
                                                        0.0f64,
                                                        dot(
                                                            K,
                                                            &raw mut r
                                                                as *mut ::core::ffi::c_double,
                                                        ),
                                                    ));
                                                            mb = *CGlobals::unfold_mapN2n.offset(
                                                                (Gh_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            'port_c_scope_37565: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii
                                                                    < *CGlobals::num_mapn2N
                                                                        .offset(mb as isize)
                                                                {
                                                                    'port_c_scope_37582: {
                                                                        MB = *(*CGlobals::mapn2N
                                                                            .offset(mb as isize))
                                                                        .offset(ii as isize);
                                                                        r0x = *(*(*CGlobals::tabr4RN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MB as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0y = *(*(*CGlobals::tabr4RN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MB as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0z = *(*(*CGlobals::tabr4RN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(MB as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0[0 as ::core::ffi::c_int
                                                                    as usize] = r0x
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + r0y as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + r0z as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        r0[1 as ::core::ffi::c_int
                                                                    as usize] = r0x
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + r0y as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + r0z as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        r0[2 as ::core::ffi::c_int
                                                                    as usize] = r0x
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + r0y as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + r0z as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        phase1 = Cmul(
                                                                    phase2,
                                                                    Cexp(
                                                                        Complex(
                                                                            0.0f64,
                                                                            -dot(K, &raw mut r0 as *mut ::core::ffi::c_double),
                                                                        ),
                                                                    ),
                                                                );
                                                                        l = 0 as ::core::ffi::c_int;
                                                                        'port_c_scope_37592: {
                                                                            MO = 0 as ::core::ffi::c_int;
                                                                            while MO < TNO1 {
                                                                                'port_c_scope_37596: {
                                                                                    'port_c_scope_37597: {
                                                                                        NO = 0 as ::core::ffi::c_int;
                                                                                        while NO
                                                                                            < TNO2
                                                                                        {
                                                                                            'port_c_scope_37601: {
                                                                                                dtmp = Cmul(
                                                                                            Conjg(
                                                                                                *(*kj_v.offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                                    .offset(MO as isize),
                                                                                            ),
                                                                                            *(*kj_v.offset(MB as isize)).offset(NO as isize),
                                                                                        );
                                                                                                dtmp1 = Cmul(
                                                                                            Conjg(
                                                                                                *(*kj_v1.offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                                    .offset(MO as isize),
                                                                                            ),
                                                                                            *(*kj_v1.offset(MB as isize)).offset(NO as isize),
                                                                                        );
                                                                                                dtmp = Cadd(
                                                                                            dtmp,
                                                                                            dtmp1,
                                                                                        );
                                                                                                dtmp = RCmul(*S1.offset((k + l) as isize), dtmp);
                                                                                                dtmp = Cmul(
                                                                                            phase1,
                                                                                            dtmp,
                                                                                        );
                                                                                                *(*(*tmp_weight.offset(index_thread as isize))
                                                                                            .offset(MB as isize))
                                                                                            .offset(NO as isize) = Cadd(
                                                                                            *(*(*tmp_weight.offset(index_thread as isize))
                                                                                                .offset(MB as isize))
                                                                                                .offset(NO as isize),
                                                                                            dtmp,
                                                                                        );
                                                                                                l += 1;
                                                                                            }
                                                                                            NO += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                MO += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    ii += 1;
                                                                }
                                                            }
                                                            k = k + TNO1 * TNO2;
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                            }
                                            MA += 1;
                                        }
                                    },
                                );
                            });
                            'port_c_scope_37255: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_37463: {
                                        'port_c_scope_37464: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::atomnum {
                                                'port_c_scope_37468: {
                                                    'port_c_scope_37469: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < *CGlobals::Norbperatom
                                                            .offset(j as isize)
                                                        {
                                                            'port_c_scope_37473: {
                                                                *(*weight.offset(j as isize))
                                                                    .offset(k as isize) = Cadd(
                                                                    *(*weight.offset(j as isize))
                                                                        .offset(k as isize),
                                                                    *(*(*tmp_weight
                                                                        .offset(l as isize))
                                                                    .offset(j as isize))
                                                                    .offset(k as isize),
                                                                );
                                                            }
                                                            k += 1;
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    l += 1;
                                }
                            }
                            let mut sumallorb: ::core::ffi::c_double = 0.0f64;
                            'port_c_scope_37257: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_37422: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < *CGlobals::Norbperatom.offset(j as isize) {
                                            sumallorb += (*(*weight.offset(j as isize))
                                                .offset(k as isize))
                                            .r;
                                            k += 1;
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            fprintf(
                                fp_EV,
                                b"%f %f %10.7f\n\0" as *const u8 as *const ::core::ffi::c_char,
                                kdis,
                                kj_e * eV2Hartree,
                                fabs(sumallorb) / coe,
                            );
                            'port_c_scope_37259: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_37341: {
                                        'port_c_scope_37342: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::Norbperatom.offset(j as isize) {
                                                'port_c_scope_37346: {
                                                    if (*(*weight.offset(j as isize))
                                                        .offset(k as isize))
                                                    .r < 0.0f64
                                                    {
                                                        'port_c_scope_37349: {
                                                            (*(*weight.offset(j as isize))
                                                                .offset(k as isize))
                                                            .r = 0.0f64;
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
                            fprintf(
                                fp_EV1,
                                b"%f %f \0" as *const u8 as *const ::core::ffi::c_char,
                                kdis,
                                kj_e * eV2Hartree,
                            );
                            'port_c_scope_37261: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_37273: {
                                        'port_c_scope_37274: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::Norbperatom.offset(j as isize) {
                                                fprintf(
                                                    fp_EV1,
                                                    b"%e \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*(*weight.offset(j as isize))
                                                        .offset(k as isize))
                                                    .r / coe,
                                                );
                                                k += 1;
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            fprintf(fp_EV1, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        iloop += 1;
                    }
                }
                free(array_i as *mut ::core::ffi::c_void);
                MPI_Barrier(CGlobals::mpi_comm_level1);
                pk1 = k1;
                pk2 = k2;
                pk3 = k3;
            }
            kloop += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_37142: {
            if fp_EV0 != NULL.cast() {
                fclose(fp_EV0);
            }
        }
    }
    if fp_EV != NULL.cast() {
        fclose(fp_EV);
    }
    if fp_EV1 != NULL.cast() {
        fclose(fp_EV1);
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_37043: {
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_tot\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            Merge_unfolding_output(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                digit,
                numprocs,
            );
            sprintf(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                b".unfold_orb\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fnjoint(
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                &raw mut file_EV as *mut ::core::ffi::c_char,
            );
            Merge_unfolding_output(
                &raw mut file_EV as *mut ::core::ffi::c_char,
                digit,
                numprocs,
            );
        }
    }
    free(K as *mut ::core::ffi::c_void);
    free(K2 as *mut ::core::ffi::c_void);
    free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
    free(a as *mut ::core::ffi::c_void);
    free(b as *mut ::core::ffi::c_void);
    free(c as *mut ::core::ffi::c_void);
    free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
    free(CGlobals::np as *mut ::core::ffi::c_void);
    free(CGlobals::mapN2rn as *mut ::core::ffi::c_void);
    free(CGlobals::num_mapn2N as *mut ::core::ffi::c_void);
    free(count_k4S as *mut ::core::ffi::c_void);
    'port_c_scope_36031: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            free(*CGlobals::mapn2N.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(CGlobals::mapn2N as *mut ::core::ffi::c_void);
    'port_c_scope_36033: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
    'port_c_scope_36035: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            free(*kj_v.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(kj_v as *mut ::core::ffi::c_void);
    'port_c_scope_36037: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_36851: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::atomnum {
                    free(*(*tmp_weight.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_36038: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            free(*tmp_weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(tmp_weight as *mut ::core::ffi::c_void);
    'port_c_scope_36040: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            free(*weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(weight as *mut ::core::ffi::c_void);
    'port_c_scope_36042: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            free(*CGlobals::Rlist.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::Rlist as *mut ::core::ffi::c_void);
    'port_c_scope_36044: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            free(*CGlobals::rlist.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::rlist as *mut ::core::ffi::c_void);
    'port_c_scope_36046: {
        i = 0 as ::core::ffi::c_int;
        while i < 21 as ::core::ffi::c_int {
            'port_c_scope_36700: {
                j = 0 as ::core::ffi::c_int;
                while j < 21 as ::core::ffi::c_int {
                    free(*(*CGlobals::_MapR.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_36047: {
        i = 0 as ::core::ffi::c_int;
        while i < 21 as ::core::ffi::c_int {
            free(*CGlobals::_MapR.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::_MapR as *mut ::core::ffi::c_void);
    'port_c_scope_36049: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            'port_c_scope_36635: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::atomnum {
                    free(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_36050: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            free(*CGlobals::tabr4RN.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::tabr4RN as *mut ::core::ffi::c_void);
    'port_c_scope_36052: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            'port_c_scope_36569: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::natom {
                    free(*(*CGlobals::rnmap.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_36053: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            free(*CGlobals::rnmap.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::rnmap as *mut ::core::ffi::c_void);
    'port_c_scope_36055: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*fracabc.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(fracabc as *mut ::core::ffi::c_void);
    free(CGlobals::Norbperatom as *mut ::core::ffi::c_void);
    'port_c_scope_36058: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
    'port_c_scope_36060: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            'port_c_scope_36451: {
                free(*CGlobals::unfold_kpoint_name.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint_name as *mut ::core::ffi::c_void);
    free(array_kloopi as *mut ::core::ffi::c_void);
    free(array_kloopj as *mut ::core::ffi::c_void);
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
    free(EIGEN as *mut ::core::ffi::c_void);
    'port_c_scope_36089: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_36233: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_36091: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_36202: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_36094: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_36165: {
                free(*C.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_36096: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_36133: {
                free(*Ctmp.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(Ctmp as *mut ::core::ffi::c_void);
    dtime(&raw mut TEtime);
    if myid == Host_ID {
        printf(
            b"<Unfolding calculations end, time=%7.5f (s)>\n\0" as *const u8
                as *const ::core::ffi::c_char,
            TEtime - TStime,
        );
    }
}
unsafe extern "C" fn volume(
    mut a: *const ::core::ffi::c_double,
    mut b: *const ::core::ffi::c_double,
    mut c: *const ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return fabs(
        *a.offset(0 as ::core::ffi::c_int as isize)
            * *b.offset(1 as ::core::ffi::c_int as isize)
            * *c.offset(2 as ::core::ffi::c_int as isize)
            + *b.offset(0 as ::core::ffi::c_int as isize)
                * *c.offset(1 as ::core::ffi::c_int as isize)
                * *a.offset(2 as ::core::ffi::c_int as isize)
            + *c.offset(0 as ::core::ffi::c_int as isize)
                * *a.offset(1 as ::core::ffi::c_int as isize)
                * *b.offset(2 as ::core::ffi::c_int as isize)
            - *c.offset(0 as ::core::ffi::c_int as isize)
                * *b.offset(1 as ::core::ffi::c_int as isize)
                * *a.offset(2 as ::core::ffi::c_int as isize)
            - *a.offset(1 as ::core::ffi::c_int as isize)
                * *b.offset(0 as ::core::ffi::c_int as isize)
                * *c.offset(2 as ::core::ffi::c_int as isize)
            - *a.offset(0 as ::core::ffi::c_int as isize)
                * *c.offset(1 as ::core::ffi::c_int as isize)
                * *b.offset(2 as ::core::ffi::c_int as isize),
    );
}
pub unsafe extern "C" fn chkr(
    mut a: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_17190: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            if *(*CGlobals::rlist.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize) == a
                && *(*CGlobals::rlist.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                    == b
                && *(*CGlobals::rlist.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                    == c
            {
                return i;
            }
            i += 1;
        }
    }
    return -(99999 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn addr(
    mut a: ::core::ffi::c_int,
    mut b: ::core::ffi::c_int,
    mut c: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut ck: ::core::ffi::c_int = 0;
    ck = chkr(a, b, c);
    if ck != -(99999 as ::core::ffi::c_int) {
        return ck;
    } else {
        'port_c_scope_16895: {
            let mut tmprlist: *mut *mut ::core::ffi::c_int =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
            tmprlist = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::nr as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_16898: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::nr {
                    'port_c_scope_17099: {
                        let fresh16 = &raw mut *tmprlist.offset(i as isize);
                        *fresh16 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_17101: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                *(*tmprlist.offset(i as isize)).offset(j as isize) =
                                    *(*CGlobals::rlist.offset(i as isize)).offset(j as isize);
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_16899: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::nr {
                    free(*CGlobals::rlist.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::rlist as *mut ::core::ffi::c_void);
            CGlobals::nr += 1;
            CGlobals::rlist = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::nr as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_16902: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::nr {
                    let fresh17 = &raw mut *CGlobals::rlist.offset(i as isize);
                    *fresh17 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(3 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    i += 1;
                }
            }
            'port_c_scope_16903: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::nr - 1 as ::core::ffi::c_int {
                    'port_c_scope_16988: {
                        j = 0 as ::core::ffi::c_int;
                        while j < 3 as ::core::ffi::c_int {
                            *(*CGlobals::rlist.offset(i as isize)).offset(j as isize) =
                                *(*tmprlist.offset(i as isize)).offset(j as isize);
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            *(*CGlobals::rlist.offset((CGlobals::nr - 1 as ::core::ffi::c_int) as isize))
                .offset(0 as ::core::ffi::c_int as isize) = a;
            *(*CGlobals::rlist.offset((CGlobals::nr - 1 as ::core::ffi::c_int) as isize))
                .offset(1 as ::core::ffi::c_int as isize) = b;
            *(*CGlobals::rlist.offset((CGlobals::nr - 1 as ::core::ffi::c_int) as isize))
                .offset(2 as ::core::ffi::c_int as isize) = c;
            'port_c_scope_16907: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::nr - 1 as ::core::ffi::c_int {
                    free(*tmprlist.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(tmprlist as *mut ::core::ffi::c_void);
            return CGlobals::nr - 1 as ::core::ffi::c_int;
        }
    };
}
unsafe extern "C" fn update_mapN2n(mut mapN2n: *mut ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut flag: ::core::ffi::c_int = 0;
    let mut tmp_mapN2n: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    tmp_mapN2n = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut ::core::ffi::c_int;
    *tmp_mapN2n.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    k = 1 as ::core::ffi::c_int;
    'port_c_scope_22306: {
        i = 1 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_22519: {
                flag = 0 as ::core::ffi::c_int;
                'port_c_scope_22521: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i {
                        if *mapN2n.offset(j as isize) == *mapN2n.offset(i as isize) {
                            *tmp_mapN2n.offset(i as isize) = *tmp_mapN2n.offset(j as isize);
                            flag = 1 as ::core::ffi::c_int;
                            break;
                        } else {
                            j += 1;
                        }
                    }
                }
                if flag == 0 as ::core::ffi::c_int {
                    'port_c_scope_22524: {
                        *tmp_mapN2n.offset(i as isize) = k;
                        k += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::natom = k;
    'port_c_scope_22308: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_22490: {
                *mapN2n.offset(i as isize) = *tmp_mapN2n.offset(i as isize);
            }
            i += 1;
        }
    }
    free(tmp_mapN2n as *mut ::core::ffi::c_void);
    CGlobals::num_mapn2N = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::natom as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_22311: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            'port_c_scope_22420: {
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_22422: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::atomnum {
                        'port_c_scope_22435: {
                            if j == *mapN2n.offset(i as isize) {
                                'port_c_scope_22438: {
                                    k += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                *CGlobals::num_mapn2N.offset(j as isize) = k;
            }
            j += 1;
        }
    }
    CGlobals::mapn2N = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::natom as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_22313: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            'port_c_scope_22377: {
                let fresh19 = &raw mut *CGlobals::mapn2N.offset(j as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(*CGlobals::num_mapn2N.offset(j as isize) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            j += 1;
        }
    }
    'port_c_scope_22314: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            'port_c_scope_22318: {
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_22320: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::atomnum {
                        'port_c_scope_22324: {
                            if j == *mapN2n.offset(i as isize) {
                                'port_c_scope_22327: {
                                    *(*CGlobals::mapn2N.offset(j as isize)).offset(k as isize) = i;
                                    k += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    };
}
unsafe extern "C" fn buildrnmap(mut mapN2n: *const ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut iR: ::core::ffi::c_int = 0;
    let mut iN: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    CGlobals::rnmap = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::nr as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_16769: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nr {
            'port_c_scope_17309: {
                let fresh13 = &raw mut *CGlobals::rnmap.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::natom as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_17311: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::natom {
                        'port_c_scope_17315: {
                            let fresh14 =
                                &raw mut *(*CGlobals::rnmap.offset(i as isize)).offset(j as isize);
                            *fresh14 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(2 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            *(*(*CGlobals::rnmap.offset(i as isize)).offset(j as isize))
                                .offset(1 as ::core::ffi::c_int as isize) =
                                -(1 as ::core::ffi::c_int);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::mapN2rn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::NR as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_16771: {
        iR = 0 as ::core::ffi::c_int;
        while iR < CGlobals::NR {
            'port_c_scope_17270: {
                let fresh15 = &raw mut *CGlobals::mapN2rn.offset(iR as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::atomnum as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            iR += 1;
        }
    }
    'port_c_scope_16772: {
        iR = 0 as ::core::ffi::c_int;
        while iR < CGlobals::NR {
            'port_c_scope_16776: {
                'port_c_scope_16777: {
                    iN = 0 as ::core::ffi::c_int;
                    while iN < CGlobals::atomnum {
                        'port_c_scope_16781: {
                            let mut tmpi: ::core::ffi::c_int = 0;
                            tmpi = addr(
                                *(*(*CGlobals::tabr4RN.offset(iR as isize)).offset(iN as isize))
                                    .offset(0 as ::core::ffi::c_int as isize),
                                *(*(*CGlobals::tabr4RN.offset(iR as isize)).offset(iN as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*(*CGlobals::tabr4RN.offset(iR as isize)).offset(iN as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                            );
                            *(*(*CGlobals::rnmap.offset(tmpi as isize))
                                .offset(*mapN2n.offset(iN as isize) as isize))
                            .offset(0 as ::core::ffi::c_int as isize) = iR;
                            *(*(*CGlobals::rnmap.offset(tmpi as isize))
                                .offset(*mapN2n.offset(iN as isize) as isize))
                            .offset(1 as ::core::ffi::c_int as isize) = iN;
                            *(*CGlobals::mapN2rn.offset(iR as isize)).offset(iN as isize) = tmpi;
                        }
                        iN += 1;
                    }
                }
            }
            iR += 1;
        }
    };
}
unsafe extern "C" fn dis(mut a: *const ::core::ffi::c_double) -> ::core::ffi::c_double {
    return sqrt(
        *a.offset(2 as ::core::ffi::c_int as isize) * *a.offset(2 as ::core::ffi::c_int as isize)
            + *a.offset(1 as ::core::ffi::c_int as isize)
                * *a.offset(1 as ::core::ffi::c_int as isize)
            + *a.offset(0 as ::core::ffi::c_int as isize)
                * *a.offset(0 as ::core::ffi::c_int as isize),
    );
}
unsafe extern "C" fn distwovec(
    mut a: *const ::core::ffi::c_double,
    mut b: *const ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return sqrt(
        (*a.offset(2 as ::core::ffi::c_int as isize) - *b.offset(2 as ::core::ffi::c_int as isize))
            * (*a.offset(2 as ::core::ffi::c_int as isize)
                - *b.offset(2 as ::core::ffi::c_int as isize))
            + (*a.offset(1 as ::core::ffi::c_int as isize)
                - *b.offset(1 as ::core::ffi::c_int as isize))
                * (*a.offset(1 as ::core::ffi::c_int as isize)
                    - *b.offset(1 as ::core::ffi::c_int as isize))
            + (*a.offset(0 as ::core::ffi::c_int as isize)
                - *b.offset(0 as ::core::ffi::c_int as isize))
                * (*a.offset(0 as ::core::ffi::c_int as isize)
                    - *b.offset(0 as ::core::ffi::c_int as isize)),
    );
}
unsafe extern "C" fn det(
    mut a: *const ::core::ffi::c_double,
    mut b: *const ::core::ffi::c_double,
    mut c: *const ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return *a.offset(0 as ::core::ffi::c_int as isize)
        * *b.offset(1 as ::core::ffi::c_int as isize)
        * *c.offset(2 as ::core::ffi::c_int as isize)
        + *b.offset(0 as ::core::ffi::c_int as isize)
            * *c.offset(1 as ::core::ffi::c_int as isize)
            * *a.offset(2 as ::core::ffi::c_int as isize)
        + *c.offset(0 as ::core::ffi::c_int as isize)
            * *a.offset(1 as ::core::ffi::c_int as isize)
            * *b.offset(2 as ::core::ffi::c_int as isize)
        - *c.offset(0 as ::core::ffi::c_int as isize)
            * *b.offset(1 as ::core::ffi::c_int as isize)
            * *a.offset(2 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize)
            * *b.offset(0 as ::core::ffi::c_int as isize)
            * *c.offset(2 as ::core::ffi::c_int as isize)
        - *a.offset(0 as ::core::ffi::c_int as isize)
            * *c.offset(1 as ::core::ffi::c_int as isize)
            * *b.offset(2 as ::core::ffi::c_int as isize);
}
unsafe extern "C" fn abc_by_ABC(mut S: *mut *mut ::core::ffi::c_double) {
    let mut detABC: ::core::ffi::c_double = CGlobals::tv[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize]
        * CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        * CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        - CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        - CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        - CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut inv: *mut *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_21312: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            let fresh18 = &raw mut *inv.offset(i as isize);
            *fresh18 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut ::core::ffi::c_double;
            i += 1;
        }
    }
    *(*inv.offset(0 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            - CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(0 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            - CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(0 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            - CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(1 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            - CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            - CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            - CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(2 as ::core::ffi::c_int as isize)).offset(0 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            - CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            - CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        (CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            - CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
            / detABC;
    'port_c_scope_21322: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21432: {
                j = 0 as ::core::ffi::c_int;
                while j < 3 as ::core::ffi::c_int {
                    *(*S.offset(i as isize)).offset(j as isize) = 0.0f64;
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_21323: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_21366: {
                j = 0 as ::core::ffi::c_int;
                while j < 3 as ::core::ffi::c_int {
                    'port_c_scope_21370: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 3 as ::core::ffi::c_int {
                            *(*S.offset(i as isize)).offset(j as isize) +=
                                *(*CGlobals::unfold_abc.offset(i as isize)).offset(k as isize)
                                    * *(*inv.offset(k as isize)).offset(j as isize);
                            k += 1;
                        }
                    }
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_21324: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*inv.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(inv as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn det1(
    mut a: *const ::core::ffi::c_double,
    mut b: *const ::core::ffi::c_double,
    mut c: *const ::core::ffi::c_double,
    mut v: *const ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return (*v.offset(0 as ::core::ffi::c_int as isize)
        - *a.offset(0 as ::core::ffi::c_int as isize)
        - *b.offset(0 as ::core::ffi::c_int as isize)
        - *c.offset(0 as ::core::ffi::c_int as isize))
        * *b.offset(1 as ::core::ffi::c_int as isize)
        * *c.offset(2 as ::core::ffi::c_int as isize)
        + *b.offset(0 as ::core::ffi::c_int as isize)
            * *c.offset(1 as ::core::ffi::c_int as isize)
            * (*v.offset(2 as ::core::ffi::c_int as isize)
                - *a.offset(2 as ::core::ffi::c_int as isize)
                - *b.offset(2 as ::core::ffi::c_int as isize)
                - *c.offset(2 as ::core::ffi::c_int as isize))
        + *c.offset(0 as ::core::ffi::c_int as isize)
            * (*v.offset(1 as ::core::ffi::c_int as isize)
                - *a.offset(1 as ::core::ffi::c_int as isize)
                - *b.offset(1 as ::core::ffi::c_int as isize)
                - *c.offset(1 as ::core::ffi::c_int as isize))
            * *b.offset(2 as ::core::ffi::c_int as isize)
        - *c.offset(0 as ::core::ffi::c_int as isize)
            * *b.offset(1 as ::core::ffi::c_int as isize)
            * (*v.offset(2 as ::core::ffi::c_int as isize)
                - *a.offset(2 as ::core::ffi::c_int as isize)
                - *b.offset(2 as ::core::ffi::c_int as isize)
                - *c.offset(2 as ::core::ffi::c_int as isize))
        - (*v.offset(1 as ::core::ffi::c_int as isize)
            - *a.offset(1 as ::core::ffi::c_int as isize)
            - *b.offset(1 as ::core::ffi::c_int as isize)
            - *c.offset(1 as ::core::ffi::c_int as isize))
            * *b.offset(0 as ::core::ffi::c_int as isize)
            * *c.offset(2 as ::core::ffi::c_int as isize)
        - (*v.offset(0 as ::core::ffi::c_int as isize)
            - *a.offset(0 as ::core::ffi::c_int as isize)
            - *b.offset(0 as ::core::ffi::c_int as isize)
            - *c.offset(0 as ::core::ffi::c_int as isize))
            * *c.offset(1 as ::core::ffi::c_int as isize)
            * *b.offset(2 as ::core::ffi::c_int as isize);
}
pub unsafe extern "C" fn insidecube(
    mut va: *const ::core::ffi::c_double,
    mut vb: *const ::core::ffi::c_double,
    mut vc: *const ::core::ffi::c_double,
    mut vatom: *const ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut chk0: ::core::ffi::c_double = det(vatom, va, vb);
    let mut chk1: ::core::ffi::c_double = det(vatom, vb, vc);
    let mut chk2: ::core::ffi::c_double = det(vatom, vc, va);
    let mut chk3: ::core::ffi::c_double = det1(vc, va, vb, vatom);
    let mut chk4: ::core::ffi::c_double = det1(va, vb, vc, vatom);
    let mut chk5: ::core::ffi::c_double = det1(vb, vc, va, vatom);
    if fabs(chk5) < 0.0000001f64 {
        return 0 as ::core::ffi::c_int;
    }
    if fabs(chk4) < 0.0000001f64 {
        return 0 as ::core::ffi::c_int;
    }
    if fabs(chk3) < 0.0000001f64 {
        return 0 as ::core::ffi::c_int;
    }
    if fabs(chk2) < 0.0000001f64 {
        chk2 = 0.0f64;
    }
    if fabs(chk1) < 0.0000001f64 {
        chk1 = 0.0f64;
    }
    if fabs(chk0) < 0.0000001f64 {
        chk0 = 0.0f64;
    }
    if chk0 * chk3 > 0.0000001f64 {
        return 0 as ::core::ffi::c_int;
    }
    if chk1 * chk4 > 0.0000001f64 {
        return 0 as ::core::ffi::c_int;
    }
    if chk2 * chk5 > 0.0000001f64 {
        return 0 as ::core::ffi::c_int;
    }
    return 1 as ::core::ffi::c_int;
}
unsafe extern "C" fn dot(
    mut v1: *const ::core::ffi::c_double,
    mut v2: *const ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut dotsum: ::core::ffi::c_double = 0.0f64;
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_15461: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            dotsum += *v1.offset(i as isize) * *v2.offset(i as isize);
            i += 1;
        }
    }
    return dotsum;
}
unsafe extern "C" fn getnorbperatom() {
    CGlobals::Norbperatom = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut ::core::ffi::c_int;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    'port_c_scope_15584: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_15646: {
                wan1 = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                *CGlobals::Norbperatom.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) = TNO1;
            }
            ct_AN += 1;
        }
    }
    CGlobals::Norb = 0 as ::core::ffi::c_int;
    let mut Ibegin: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    Ibegin = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_15589: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_15601: {
                *Ibegin.offset(i as isize) = CGlobals::Norb;
                CGlobals::Norb += *CGlobals::Norbperatom.offset(i as isize);
            }
            i += 1;
        }
    }
    free(Ibegin as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn AddR(
    a: ::core::ffi::c_int,
    b: ::core::ffi::c_int,
    c: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    if MapR(a, b, c) == -(1 as ::core::ffi::c_int) {
        'port_c_scope_15869: {
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            let mut tmpRlist: *mut *mut ::core::ffi::c_int =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
            tmpRlist = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::NR as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_15883: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR {
                    'port_c_scope_16209: {
                        let fresh4 = &raw mut *tmpRlist.offset(i as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_16211: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_16215: {
                                    *(*tmpRlist.offset(i as isize)).offset(j as isize) =
                                        *(*CGlobals::Rlist.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_15884: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR {
                    free(*CGlobals::Rlist.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::Rlist as *mut ::core::ffi::c_void);
            CGlobals::NR += 1;
            CGlobals::Rlist = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::NR as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_15887: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR {
                    'port_c_scope_16143: {
                        let fresh5 = &raw mut *CGlobals::Rlist.offset(i as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            *(*CGlobals::Rlist.offset((CGlobals::NR - 1 as ::core::ffi::c_int) as isize))
                .offset(0 as ::core::ffi::c_int as isize) = a;
            *(*CGlobals::Rlist.offset((CGlobals::NR - 1 as ::core::ffi::c_int) as isize))
                .offset(1 as ::core::ffi::c_int as isize) = b;
            *(*CGlobals::Rlist.offset((CGlobals::NR - 1 as ::core::ffi::c_int) as isize))
                .offset(2 as ::core::ffi::c_int as isize) = c;
            'port_c_scope_15891: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR - 1 as ::core::ffi::c_int {
                    'port_c_scope_16058: {
                        j = 0 as ::core::ffi::c_int;
                        while j < 3 as ::core::ffi::c_int {
                            *(*CGlobals::Rlist.offset(i as isize)).offset(j as isize) =
                                *(*tmpRlist.offset(i as isize)).offset(j as isize);
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            *(*(*CGlobals::_MapR.offset((a + 10 as ::core::ffi::c_int) as isize))
                .offset((b + 10 as ::core::ffi::c_int) as isize))
            .offset((c + 10 as ::core::ffi::c_int) as isize) =
                CGlobals::NR - 1 as ::core::ffi::c_int;
            'port_c_scope_15894: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR - 1 as ::core::ffi::c_int {
                    free(*tmpRlist.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(tmpRlist as *mut ::core::ffi::c_void);
            return MapR(a, b, c);
        }
    } else {
        return MapR(a, b, c);
    };
}
unsafe extern "C" fn buildMapRlist() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut imap: ::core::ffi::c_int = 0;
    CGlobals::_MapR = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(21 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_15703: {
        i = 0 as ::core::ffi::c_int;
        while i < 21 as ::core::ffi::c_int {
            'port_c_scope_16427: {
                let fresh1 = &raw mut *CGlobals::_MapR.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(21 as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_16429: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 21 as ::core::ffi::c_int {
                        'port_c_scope_16433: {
                            let fresh2 =
                                &raw mut *(*CGlobals::_MapR.offset(i as isize)).offset(j as isize);
                            *fresh2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(21 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            'port_c_scope_16435: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 21 as ::core::ffi::c_int {
                                    *(*(*CGlobals::_MapR.offset(i as isize)).offset(j as isize))
                                        .offset(k as isize) = -(1 as ::core::ffi::c_int);
                                    k += 1;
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
    *(*(*CGlobals::_MapR.offset(10 as ::core::ffi::c_int as isize))
        .offset(10 as ::core::ffi::c_int as isize))
    .offset(10 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    CGlobals::NR = 1 as ::core::ffi::c_int;
    CGlobals::Rlist = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::NR as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_15707: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            'port_c_scope_16350: {
                let fresh3 = &raw mut *CGlobals::Rlist.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_16352: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_16356: {
                            *(*CGlobals::Rlist.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut wan1: ::core::ffi::c_int = 0;
    let mut wan2: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut TNO2: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut Tmp_Vec: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    'port_c_scope_15712: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_15716: {
                'port_c_scope_15717: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_15721: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Rn = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            AddR(
                                *(*CGlobals::atv_ijk.offset(Rn as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                *(*CGlobals::atv_ijk.offset(Rn as isize))
                                    .offset(2 as ::core::ffi::c_int as isize),
                                *(*CGlobals::atv_ijk.offset(Rn as isize))
                                    .offset(3 as ::core::ffi::c_int as isize),
                            );
                            if CGlobals::exitcode == 1 as ::core::ffi::c_int {
                                'port_c_scope_15727: {
                                    'port_c_scope_15728: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 21 as ::core::ffi::c_int {
                                            'port_c_scope_15793: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < 21 as ::core::ffi::c_int {
                                                    free(
                                                        *(*CGlobals::_MapR.offset(i as isize))
                                                            .offset(j as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    j += 1;
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    'port_c_scope_15729: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 21 as ::core::ffi::c_int {
                                            free(*CGlobals::_MapR.offset(i as isize)
                                                as *mut ::core::ffi::c_void);
                                            i += 1;
                                        }
                                    }
                                    free(CGlobals::_MapR as *mut ::core::ffi::c_void);
                                    'port_c_scope_15731: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::NR {
                                            free(*CGlobals::Rlist.offset(i as isize)
                                                as *mut ::core::ffi::c_void);
                                            i += 1;
                                        }
                                    }
                                    free(CGlobals::Rlist as *mut ::core::ffi::c_void);
                                    return;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            Gc_AN += 1;
        }
    };
}
unsafe extern "C" fn buildtabr4RN(
    mut a: *const ::core::ffi::c_double,
    mut b: *const ::core::ffi::c_double,
    mut c: *const ::core::ffi::c_double,
    mut origin: *mut ::core::ffi::c_double,
    mut mapN2n: *const ::core::ffi::c_int,
) {
    let mut A: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut B: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut C: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Atoms: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tmp: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    A = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    C = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    *A.offset(0 as ::core::ffi::c_int as isize) =
        CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    *A.offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    *A.offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    *B.offset(0 as ::core::ffi::c_int as isize) =
        CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    *B.offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    *B.offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    *C.offset(0 as ::core::ffi::c_int as isize) =
        CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize];
    *C.offset(1 as ::core::ffi::c_int as isize) =
        CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize];
    *C.offset(2 as ::core::ffi::c_int as isize) =
        CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut iR: ::core::ffi::c_int = 0;
    let mut iN: ::core::ffi::c_int = 0;
    let mut esti: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut estj: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut estk: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    Atoms = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_16552: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_21087: {
                let fresh6 = &raw mut *Atoms.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_21089: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        *(*Atoms.offset(i as isize)).offset(j as isize) = *(*CGlobals::Gxyz
                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                        .offset((j + 1 as ::core::ffi::c_int) as isize);
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    let mut X: ::core::ffi::c_double = 0.;
    let mut Y: ::core::ffi::c_double = 0.;
    let mut Z: ::core::ffi::c_double = 0.;
    tmp = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::tabr4RN = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::NR as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_16556: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::NR {
            'port_c_scope_20987: {
                let fresh7 = &raw mut *CGlobals::tabr4RN.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(CGlobals::atomnum as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_20989: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum {
                        'port_c_scope_20993: {
                            let fresh8 = &raw mut *(*CGlobals::tabr4RN.offset(i as isize))
                                .offset(j as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                            *(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize))
                                .offset(0 as ::core::ffi::c_int as isize) =
                                -(99999 as ::core::ffi::c_int);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if fabs(*origin.offset(0 as ::core::ffi::c_int as isize) + 0.9999900023114f64)
        < 0.00000000001f64
        && fabs(*origin.offset(1 as ::core::ffi::c_int as isize) + 0.9999900047614f64)
            < 0.00000000001f64
        && fabs(*origin.offset(2 as ::core::ffi::c_int as isize) + 0.9999900058914f64)
            < 0.00000000001f64
    {
        'port_c_scope_19125: {
            let mut orgx: ::core::ffi::c_double = 0.;
            let mut orgy: ::core::ffi::c_double = 0.;
            let mut orgz: ::core::ffi::c_double = 0.;
            let mut reforgx: ::core::ffi::c_double = 0.;
            let mut reforgy: ::core::ffi::c_double = 0.;
            let mut reforgz: ::core::ffi::c_double = 0.;
            reforgx = *(*Atoms.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                - *a.offset(0 as ::core::ffi::c_int as isize)
                - *b.offset(0 as ::core::ffi::c_int as isize)
                - *c.offset(0 as ::core::ffi::c_int as isize)
                + 0.124966998688568f64
                    * (*a.offset(0 as ::core::ffi::c_int as isize)
                        + *b.offset(0 as ::core::ffi::c_int as isize)
                        + *c.offset(0 as ::core::ffi::c_int as isize));
            reforgy = *(*Atoms.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                - *a.offset(1 as ::core::ffi::c_int as isize)
                - *b.offset(1 as ::core::ffi::c_int as isize)
                - *c.offset(1 as ::core::ffi::c_int as isize)
                + 0.124966997688568f64
                    * (*a.offset(1 as ::core::ffi::c_int as isize)
                        + *b.offset(1 as ::core::ffi::c_int as isize)
                        + *c.offset(1 as ::core::ffi::c_int as isize));
            reforgz = *(*Atoms.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
                - *a.offset(2 as ::core::ffi::c_int as isize)
                - *b.offset(2 as ::core::ffi::c_int as isize)
                - *c.offset(2 as ::core::ffi::c_int as isize)
                + 0.124966996688568f64
                    * (*a.offset(2 as ::core::ffi::c_int as isize)
                        + *b.offset(2 as ::core::ffi::c_int as isize)
                        + *c.offset(2 as ::core::ffi::c_int as isize));
            let mut nrtable: *mut *mut *mut ::core::ffi::c_int =
                ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
            nrtable = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(8 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_19133: {
                i = 0 as ::core::ffi::c_int;
                while i < 8 as ::core::ffi::c_int {
                    'port_c_scope_20733: {
                        let fresh9 = &raw mut *nrtable.offset(i as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(8 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_20735: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 8 as ::core::ffi::c_int {
                                'port_c_scope_20739: {
                                    let fresh10 =
                                        &raw mut *(*nrtable.offset(i as isize)).offset(j as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(8 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            let mut tmpi: ::core::ffi::c_int = 0;
            let mut tmpj: ::core::ffi::c_int = 0;
            let mut tmpk: ::core::ffi::c_int = 0;
            'port_c_scope_19135: {
                tmpi = 0 as ::core::ffi::c_int;
                while tmpi < 8 as ::core::ffi::c_int {
                    'port_c_scope_19575: {
                        tmpj = 0 as ::core::ffi::c_int;
                        while tmpj < 8 as ::core::ffi::c_int {
                            'port_c_scope_19579: {
                                tmpk = 0 as ::core::ffi::c_int;
                                while tmpk < 8 as ::core::ffi::c_int {
                                    'port_c_scope_19583: {
                                        CGlobals::nr = 1 as ::core::ffi::c_int;
                                        CGlobals::rlist = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_int;
                                        'port_c_scope_19586: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < 1 as ::core::ffi::c_int {
                                                'port_c_scope_20649: {
                                                    let fresh11 = &raw mut *CGlobals::rlist
                                                        .offset(i as isize);
                                                    *fresh11 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_int,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(3 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_int;
                                                    'port_c_scope_20651: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < 3 as ::core::ffi::c_int {
                                                            'port_c_scope_20655: {
                                                                *(*CGlobals::rlist
                                                                    .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    0 as ::core::ffi::c_int;
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                        'port_c_scope_19587: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::atomnum {
                                                *(*(*CGlobals::tabr4RN
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(j as isize))
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                    -(99999 as ::core::ffi::c_int);
                                                j += 1;
                                            }
                                        }
                                        orgx = reforgx
                                            + tmpi as ::core::ffi::c_double
                                                * *a.offset(0 as ::core::ffi::c_int as isize)
                                                / 8.0f64
                                            + tmpj as ::core::ffi::c_double
                                                * *b.offset(0 as ::core::ffi::c_int as isize)
                                                / 8.0f64
                                            + tmpk as ::core::ffi::c_double
                                                * *c.offset(0 as ::core::ffi::c_int as isize)
                                                / 8.0f64;
                                        orgy = reforgy
                                            + tmpi as ::core::ffi::c_double
                                                * *a.offset(1 as ::core::ffi::c_int as isize)
                                                / 8.0f64
                                            + tmpj as ::core::ffi::c_double
                                                * *b.offset(1 as ::core::ffi::c_int as isize)
                                                / 8.0f64
                                            + tmpk as ::core::ffi::c_double
                                                * *c.offset(1 as ::core::ffi::c_int as isize)
                                                / 8.0f64;
                                        orgz = reforgz
                                            + tmpi as ::core::ffi::c_double
                                                * *a.offset(2 as ::core::ffi::c_int as isize)
                                                / 8.0f64
                                            + tmpj as ::core::ffi::c_double
                                                * *b.offset(2 as ::core::ffi::c_int as isize)
                                                / 8.0f64
                                            + tmpk as ::core::ffi::c_double
                                                * *c.offset(2 as ::core::ffi::c_int as isize)
                                                / 8.0f64;
                                        'port_c_scope_19591: {
                                            iN = 0 as ::core::ffi::c_int;
                                            while iN < CGlobals::atomnum {
                                                'port_c_scope_19802: {
                                                    let mut estl: ::core::ffi::c_double = 9999.0f64;
                                                    let mut X: ::core::ffi::c_double =
                                                        *(*CGlobals::Rlist.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as ::core::ffi::c_double
                                                            * *A.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                            + *(*CGlobals::Rlist.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * *B.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *(*CGlobals::Rlist.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * *C.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *(*Atoms.offset(iN as isize)).offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            );
                                                    let mut Y: ::core::ffi::c_double =
                                                        *(*CGlobals::Rlist.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as ::core::ffi::c_double
                                                            * *A.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            + *(*CGlobals::Rlist.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * *B.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *(*CGlobals::Rlist.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * *C.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *(*Atoms.offset(iN as isize)).offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                    let mut Z: ::core::ffi::c_double =
                                                        *(*CGlobals::Rlist.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                            as ::core::ffi::c_double
                                                            * *A.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            + *(*CGlobals::Rlist.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * *B.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *(*CGlobals::Rlist.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                                as ::core::ffi::c_double
                                                                * *C.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *(*Atoms.offset(iN as isize)).offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                    'port_c_scope_19807: {
                                                        i = -(2 as ::core::ffi::c_int)
                                                            * CGlobals::atomnum;
                                                        while i
                                                            <= 2 as ::core::ffi::c_int
                                                                * CGlobals::atomnum
                                                        {
                                                            'port_c_scope_20266: {
                                                                j = -(2 as ::core::ffi::c_int)
                                                                    * CGlobals::atomnum;
                                                                while j
                                                                    <= 2 as ::core::ffi::c_int
                                                                        * CGlobals::atomnum
                                                                {
                                                                    'port_c_scope_20270: {
                                                                        k = -(2
                                                                            as ::core::ffi::c_int)
                                                                            * CGlobals::atomnum;
                                                                        while k <= 2
                                                                            as ::core::ffi::c_int
                                                                            * CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_20274: {
                                                                                let mut x: ::core::ffi::c_double = i
                                                                                    as ::core::ffi::c_double
                                                                                    * *a.offset(0 as ::core::ffi::c_int as isize)
                                                                                    + j as ::core::ffi::c_double
                                                                                        * *b.offset(0 as ::core::ffi::c_int as isize)
                                                                                    + k as ::core::ffi::c_double
                                                                                        * *c.offset(0 as ::core::ffi::c_int as isize) + orgx;
                                                                                let mut y: ::core::ffi::c_double = i
                                                                                    as ::core::ffi::c_double
                                                                                    * *a.offset(1 as ::core::ffi::c_int as isize)
                                                                                    + j as ::core::ffi::c_double
                                                                                        * *b.offset(1 as ::core::ffi::c_int as isize)
                                                                                    + k as ::core::ffi::c_double
                                                                                        * *c.offset(1 as ::core::ffi::c_int as isize) + orgy;
                                                                                let mut z: ::core::ffi::c_double = i
                                                                                    as ::core::ffi::c_double
                                                                                    * *a.offset(2 as ::core::ffi::c_int as isize)
                                                                                    + j as ::core::ffi::c_double
                                                                                        * *b.offset(2 as ::core::ffi::c_int as isize)
                                                                                    + k as ::core::ffi::c_double
                                                                                        * *c.offset(2 as ::core::ffi::c_int as isize) + orgz;
                                                                                *tmp.offset(0 as ::core::ffi::c_int as isize) = X - x;
                                                                                *tmp.offset(1 as ::core::ffi::c_int as isize) = Y - y;
                                                                                *tmp.offset(2 as ::core::ffi::c_int as isize) = Z - z;
                                                                                if dis(tmp) < estl {
                                                                                    'port_c_scope_20283: {
                                                                                        estl = dis(
                                                                                            tmp,
                                                                                        );
                                                                                        esti = i;
                                                                                        estj = j;
                                                                                        estk = k;
                                                                                    }
                                                                                }
                                                                            }
                                                                            k += 5 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                    j += 5 as ::core::ffi::c_int;
                                                                }
                                                            }
                                                            i += 5 as ::core::ffi::c_int;
                                                        }
                                                    }
                                                    let mut leave: ::core::ffi::c_int =
                                                        0 as ::core::ffi::c_int;
                                                    'port_c_scope_19809: {
                                                        i = esti - 10 as ::core::ffi::c_int;
                                                        'port_buildtabr4RN_16: while i
                                                            <= esti + 10 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_19813: {
                                                                if leave == 1 as ::core::ffi::c_int
                                                                {
                                                                    break 'port_buildtabr4RN_16;
                                                                }
                                                                'port_c_scope_19815: {
                                                                    j = estj
                                                                        - 10 as ::core::ffi::c_int;
                                                                    'port_buildtabr4RN_17: while j
                                                                        <= estj + 10
                                                                            as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_19819: {
                                                                            if leave
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        break 'port_buildtabr4RN_17;
                                                                    }
                                                                            'port_c_scope_19821: {
                                                                                k = estk - 10
                                                                            as ::core::ffi::c_int;
                                                                                'port_buildtabr4RN_18: while k <= estk + 10
                                                                            as ::core::ffi::c_int
                                                                        {
'port_c_scope_19825: {
                                                                            let mut x: ::core::ffi::c_double = i
                                                                                as ::core::ffi::c_double
                                                                                * *a.offset(0 as ::core::ffi::c_int as isize)
                                                                                + j as ::core::ffi::c_double
                                                                                    * *b.offset(0 as ::core::ffi::c_int as isize)
                                                                                + k as ::core::ffi::c_double
                                                                                    * *c.offset(0 as ::core::ffi::c_int as isize) + orgx;
                                                                            let mut y: ::core::ffi::c_double = i
                                                                                as ::core::ffi::c_double
                                                                                * *a.offset(1 as ::core::ffi::c_int as isize)
                                                                                + j as ::core::ffi::c_double
                                                                                    * *b.offset(1 as ::core::ffi::c_int as isize)
                                                                                + k as ::core::ffi::c_double
                                                                                    * *c.offset(1 as ::core::ffi::c_int as isize) + orgy;
                                                                            let mut z: ::core::ffi::c_double = i
                                                                                as ::core::ffi::c_double
                                                                                * *a.offset(2 as ::core::ffi::c_int as isize)
                                                                                + j as ::core::ffi::c_double
                                                                                    * *b.offset(2 as ::core::ffi::c_int as isize)
                                                                                + k as ::core::ffi::c_double
                                                                                    * *c.offset(2 as ::core::ffi::c_int as isize) + orgz;
                                                                            *tmp.offset(0 as ::core::ffi::c_int as isize) = X - x;
                                                                            *tmp.offset(1 as ::core::ffi::c_int as isize) = Y - y;
                                                                            *tmp.offset(2 as ::core::ffi::c_int as isize) = Z - z;
                                                                            if insidecube(
                                                                                a, b, c, tmp,
                                                                            ) != 0
                                                                            {
                                                                                *(*(*CGlobals::tabr4RN.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(iN as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize) = i;
                                                                                *(*(*CGlobals::tabr4RN.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(iN as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize) = j;
                                                                                *(*(*CGlobals::tabr4RN.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(iN as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize) = k;
                                                                                addr(i, j, k);
                                                                                leave = 1 as ::core::ffi::c_int;
                                                                                break 'port_buildtabr4RN_18;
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
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                iN += 1;
                                            }
                                        }
                                        *(*(*nrtable.offset(tmpi as isize))
                                            .offset(tmpj as isize))
                                        .offset(tmpk as isize) = CGlobals::nr;
                                        'port_c_scope_19593: {
                                            iN = 0 as ::core::ffi::c_int;
                                            while iN < CGlobals::atomnum {
                                                'port_c_scope_19627: {
                                                    let mut chka: ::core::ffi::c_int =
                                                        *(*(*CGlobals::tabr4RN.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(iN as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize);
                                                    let mut chkb: ::core::ffi::c_int =
                                                        *(*(*CGlobals::tabr4RN.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(iN as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    let mut chkc: ::core::ffi::c_int =
                                                        *(*(*CGlobals::tabr4RN.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(iN as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    let mut chkn: ::core::ffi::c_int =
                                                        *mapN2n.offset(iN as isize);
                                                    let mut iNp: ::core::ffi::c_int = 0;
                                                    'port_c_scope_19633: {
                                                        iNp = iN + 1 as ::core::ffi::c_int;
                                                        while iNp < CGlobals::atomnum {
                                                            if chka
                                                                == *(*(*CGlobals::tabr4RN.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(iNp as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                && chkb
                                                                    == *(*(*CGlobals::tabr4RN
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(iNp as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                && chkc
                                                                    == *(*(*CGlobals::tabr4RN
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(iNp as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                && chkn
                                                                    == *mapN2n.offset(iNp as isize)
                                                            {
                                                                *(*(*nrtable
                                                                    .offset(tmpi as isize))
                                                                .offset(tmpj as isize))
                                                                .offset(tmpk as isize) =
                                                                    -(1 as ::core::ffi::c_int);
                                                            }
                                                            iNp += 1;
                                                        }
                                                    }
                                                }
                                                iN += 1;
                                            }
                                        }
                                        'port_c_scope_19594: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::nr {
                                                free(*CGlobals::rlist.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                                i += 1;
                                            }
                                        }
                                        free(CGlobals::rlist as *mut ::core::ffi::c_void);
                                    }
                                    tmpk += 1;
                                }
                            }
                            tmpj += 1;
                        }
                    }
                    tmpi += 1;
                }
            }
            let mut smallestnr: ::core::ffi::c_int = 0;
            let mut leave: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
            'port_c_scope_19138: {
                tmpi = 0 as ::core::ffi::c_int;
                'port_buildtabr4RN_22: while tmpi < 8 as ::core::ffi::c_int {
                    if leave == 1 as ::core::ffi::c_int {
                        break 'port_buildtabr4RN_22;
                    }
                    'port_c_scope_19489: {
                        tmpj = 0 as ::core::ffi::c_int;
                        'port_buildtabr4RN_23: while tmpj < 8 as ::core::ffi::c_int {
                            if leave == 1 as ::core::ffi::c_int {
                                break 'port_buildtabr4RN_23;
                            }
                            'port_c_scope_19495: {
                                tmpk = 0 as ::core::ffi::c_int;
                                'port_buildtabr4RN_24: while tmpk < 8 as ::core::ffi::c_int {
                                    if *(*(*nrtable.offset(tmpi as isize)).offset(tmpj as isize))
                                        .offset(tmpk as isize)
                                        > 0 as ::core::ffi::c_int
                                    {
                                        smallestnr = *(*(*nrtable.offset(tmpi as isize))
                                            .offset(tmpj as isize))
                                        .offset(tmpk as isize);
                                        leave = 1 as ::core::ffi::c_int;
                                        break 'port_buildtabr4RN_24;
                                    } else {
                                        tmpk += 1;
                                    }
                                }
                            }
                            tmpj += 1;
                        }
                    }
                    tmpi += 1;
                }
            }
            'port_c_scope_19139: {
                tmpi = 0 as ::core::ffi::c_int;
                while tmpi < 8 as ::core::ffi::c_int {
                    'port_c_scope_19401: {
                        tmpj = 0 as ::core::ffi::c_int;
                        while tmpj < 8 as ::core::ffi::c_int {
                            'port_c_scope_19405: {
                                tmpk = 0 as ::core::ffi::c_int;
                                while tmpk < 8 as ::core::ffi::c_int {
                                    if *(*(*nrtable.offset(tmpi as isize)).offset(tmpj as isize))
                                        .offset(tmpk as isize)
                                        > 0 as ::core::ffi::c_int
                                        && *(*(*nrtable.offset(tmpi as isize))
                                            .offset(tmpj as isize))
                                        .offset(tmpk as isize)
                                            < smallestnr
                                    {
                                        smallestnr = *(*(*nrtable.offset(tmpi as isize))
                                            .offset(tmpj as isize))
                                        .offset(tmpk as isize);
                                    }
                                    tmpk += 1;
                                }
                            }
                            tmpj += 1;
                        }
                    }
                    tmpi += 1;
                }
            }
            'port_c_scope_19140: {
                tmpi = 0 as ::core::ffi::c_int;
                while tmpi < 8 as ::core::ffi::c_int {
                    'port_c_scope_19211: {
                        tmpj = 0 as ::core::ffi::c_int;
                        while tmpj < 8 as ::core::ffi::c_int {
                            'port_c_scope_19215: {
                                tmpk = 0 as ::core::ffi::c_int;
                                while tmpk < 8 as ::core::ffi::c_int {
                                    if *(*(*nrtable.offset(tmpi as isize)).offset(tmpj as isize))
                                        .offset(tmpk as isize)
                                        == smallestnr
                                    {
                                        'port_c_scope_19221: {
                                            *origin.offset(0 as ::core::ffi::c_int as isize) =
                                                reforgx
                                                    + tmpi as ::core::ffi::c_double
                                                        * *a.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64
                                                    + tmpj as ::core::ffi::c_double
                                                        * *b.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64
                                                    + tmpk as ::core::ffi::c_double
                                                        * *c.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64;
                                            *origin.offset(1 as ::core::ffi::c_int as isize) =
                                                reforgy
                                                    + tmpi as ::core::ffi::c_double
                                                        * *a.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64
                                                    + tmpj as ::core::ffi::c_double
                                                        * *b.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64
                                                    + tmpk as ::core::ffi::c_double
                                                        * *c.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64;
                                            *origin.offset(2 as ::core::ffi::c_int as isize) =
                                                reforgz
                                                    + tmpi as ::core::ffi::c_double
                                                        * *a.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64
                                                    + tmpj as ::core::ffi::c_double
                                                        * *b.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64
                                                    + tmpk as ::core::ffi::c_double
                                                        * *c.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        )
                                                        / 8.0f64;
                                        }
                                    }
                                    tmpk += 1;
                                }
                            }
                            tmpj += 1;
                        }
                    }
                    tmpi += 1;
                }
            }
            'port_c_scope_19141: {
                i = 0 as ::core::ffi::c_int;
                while i < 8 as ::core::ffi::c_int {
                    'port_c_scope_19175: {
                        j = 0 as ::core::ffi::c_int;
                        while j < 8 as ::core::ffi::c_int {
                            free(*(*nrtable.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_19142: {
                i = 0 as ::core::ffi::c_int;
                while i < 8 as ::core::ffi::c_int {
                    free(*nrtable.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(nrtable as *mut ::core::ffi::c_void);
        }
    }
    CGlobals::nr = 1 as ::core::ffi::c_int;
    CGlobals::rlist = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(1 as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_16560: {
        i = 0 as ::core::ffi::c_int;
        while i < 1 as ::core::ffi::c_int {
            'port_c_scope_19064: {
                let fresh12 = &raw mut *CGlobals::rlist.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_19066: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_19070: {
                            *(*CGlobals::rlist.offset(i as isize)).offset(j as isize) =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_16561: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            *(*(*CGlobals::tabr4RN.offset(0 as ::core::ffi::c_int as isize)).offset(j as isize))
                .offset(0 as ::core::ffi::c_int as isize) = -(99999 as ::core::ffi::c_int);
            j += 1;
        }
    }
    let mut shiftorigin: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    'port_c_scope_16563: {
        iR = 0 as ::core::ffi::c_int;
        'port_buildtabr4RN_37: while iR < CGlobals::NR {
            'port_c_scope_17692: {
                'port_c_scope_17693: {
                    iN = 0 as ::core::ffi::c_int;
                    'port_buildtabr4RN_38: while iN < CGlobals::atomnum {
                        'port_c_scope_17703: {
                            let mut estl: ::core::ffi::c_double = 9999.0f64;
                            let mut X: ::core::ffi::c_double = *(*CGlobals::Rlist
                                .offset(iR as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_double
                                * *A.offset(0 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::Rlist.offset(iR as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *B.offset(0 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::Rlist.offset(iR as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *C.offset(0 as ::core::ffi::c_int as isize)
                                + *(*Atoms.offset(iN as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                            let mut Y: ::core::ffi::c_double = *(*CGlobals::Rlist
                                .offset(iR as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_double
                                * *A.offset(1 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::Rlist.offset(iR as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *B.offset(1 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::Rlist.offset(iR as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *C.offset(1 as ::core::ffi::c_int as isize)
                                + *(*Atoms.offset(iN as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            let mut Z: ::core::ffi::c_double = *(*CGlobals::Rlist
                                .offset(iR as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                                as ::core::ffi::c_double
                                * *A.offset(2 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::Rlist.offset(iR as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *B.offset(2 as ::core::ffi::c_int as isize)
                                + *(*CGlobals::Rlist.offset(iR as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                    as ::core::ffi::c_double
                                    * *C.offset(2 as ::core::ffi::c_int as isize)
                                + *(*Atoms.offset(iN as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            'port_c_scope_17708: {
                                i = -(2 as ::core::ffi::c_int) * CGlobals::atomnum;
                                while i <= 2 as ::core::ffi::c_int * CGlobals::atomnum {
                                    'port_c_scope_18739: {
                                        j = -(2 as ::core::ffi::c_int) * CGlobals::atomnum;
                                        while j <= 2 as ::core::ffi::c_int * CGlobals::atomnum {
                                            'port_c_scope_18743: {
                                                k = -(2 as ::core::ffi::c_int) * CGlobals::atomnum;
                                                while k
                                                    <= 2 as ::core::ffi::c_int * CGlobals::atomnum
                                                {
                                                    'port_c_scope_18747: {
                                                        let mut x: ::core::ffi::c_double = i
                                                            as ::core::ffi::c_double
                                                            * *a.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                            + j as ::core::ffi::c_double
                                                                * *b.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + k as ::core::ffi::c_double
                                                                * *c.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *origin.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            );
                                                        let mut y: ::core::ffi::c_double = i
                                                            as ::core::ffi::c_double
                                                            * *a.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            )
                                                            + j as ::core::ffi::c_double
                                                                * *b.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + k as ::core::ffi::c_double
                                                                * *c.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *origin.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            );
                                                        let mut z: ::core::ffi::c_double = i
                                                            as ::core::ffi::c_double
                                                            * *a.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            )
                                                            + j as ::core::ffi::c_double
                                                                * *b.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + k as ::core::ffi::c_double
                                                                * *c.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                            + *origin.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            );
                                                        *tmp.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ) = X - x;
                                                        *tmp.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ) = Y - y;
                                                        *tmp.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ) = Z - z;
                                                        if dis(tmp) < estl {
                                                            'port_c_scope_18756: {
                                                                estl = dis(tmp);
                                                                esti = i;
                                                                estj = j;
                                                                estk = k;
                                                            }
                                                        }
                                                    }
                                                    k += 5 as ::core::ffi::c_int;
                                                }
                                            }
                                            j += 5 as ::core::ffi::c_int;
                                        }
                                    }
                                    i += 5 as ::core::ffi::c_int;
                                }
                            }
                            let mut leave: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                            'port_c_scope_17710: {
                                i = esti - 10 as ::core::ffi::c_int;
                                'port_buildtabr4RN_42: while i <= esti + 10 as ::core::ffi::c_int {
                                    'port_c_scope_17737: {
                                        if leave == 1 as ::core::ffi::c_int {
                                            break 'port_buildtabr4RN_42;
                                        }
                                        'port_c_scope_17739: {
                                            j = estj - 10 as ::core::ffi::c_int;
                                            'port_buildtabr4RN_43: while j
                                                <= estj + 10 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_17743: {
                                                    if leave == 1 as ::core::ffi::c_int {
                                                        break 'port_buildtabr4RN_43;
                                                    }
                                                    'port_c_scope_17745: {
                                                        k = estk - 10 as ::core::ffi::c_int;
                                                        'port_buildtabr4RN_44: while k
                                                            <= estk + 10 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_17749: {
                                                                let mut x: ::core::ffi::c_double = i
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + j as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + k as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *origin.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                let mut y: ::core::ffi::c_double = i
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + j as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + k as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *origin.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                let mut z: ::core::ffi::c_double = i
                                                                    as ::core::ffi::c_double
                                                                    * *a.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                    + j as ::core::ffi::c_double
                                                                        * *b.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + k as ::core::ffi::c_double
                                                                        * *c.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        )
                                                                    + *origin.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    );
                                                                *tmp.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = X - x;
                                                                *tmp.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Y - y;
                                                                *tmp.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ) = Z - z;
                                                                if insidecube(a, b, c, tmp) != 0 {
                                                                    *(*(*CGlobals::tabr4RN
                                                                        .offset(iR as isize))
                                                                    .offset(iN as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) = i;
                                                                    *(*(*CGlobals::tabr4RN
                                                                        .offset(iR as isize))
                                                                    .offset(iN as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) = j;
                                                                    *(*(*CGlobals::tabr4RN
                                                                        .offset(iR as isize))
                                                                    .offset(iN as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) = k;
                                                                    addr(i, j, k);
                                                                    leave = 1 as ::core::ffi::c_int;
                                                                    break 'port_buildtabr4RN_44;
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
                                    i += 1;
                                }
                            }
                            if *(*(*CGlobals::tabr4RN.offset(iR as isize)).offset(iN as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                                == -(99999 as ::core::ffi::c_int)
                            {
                                shiftorigin = 1 as ::core::ffi::c_int;
                                break 'port_buildtabr4RN_38;
                            }
                        }
                        iN += 1;
                    }
                }
                if shiftorigin == 1 as ::core::ffi::c_int {
                    break 'port_buildtabr4RN_37;
                }
            }
            iR += 1;
        }
    }
    'port_c_scope_16564: {
        iR = 0 as ::core::ffi::c_int;
        'port_buildtabr4RN_45: while iR < CGlobals::NR {
            'port_c_scope_17412: {
                if shiftorigin == 1 as ::core::ffi::c_int {
                    break 'port_buildtabr4RN_45;
                }
                'port_c_scope_17414: {
                    iN = 0 as ::core::ffi::c_int;
                    while iN < CGlobals::atomnum {
                        'port_c_scope_17418: {
                            let mut chka: ::core::ffi::c_int =
                                *(*(*CGlobals::tabr4RN.offset(iR as isize)).offset(iN as isize))
                                    .offset(0 as ::core::ffi::c_int as isize);
                            let mut chkb: ::core::ffi::c_int =
                                *(*(*CGlobals::tabr4RN.offset(iR as isize)).offset(iN as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            let mut chkc: ::core::ffi::c_int =
                                *(*(*CGlobals::tabr4RN.offset(iR as isize)).offset(iN as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            let mut chkn: ::core::ffi::c_int = *mapN2n.offset(iN as isize);
                            let mut iNp: ::core::ffi::c_int = 0;
                            let mut iRp: ::core::ffi::c_int = 0;
                            'port_c_scope_17424: {
                                iNp = iN + 1 as ::core::ffi::c_int;
                                'port_buildtabr4RN_47: while iNp < CGlobals::atomnum {
                                    if shiftorigin == 1 as ::core::ffi::c_int
                                        || chka
                                            == *(*(*CGlobals::tabr4RN.offset(iR as isize))
                                                .offset(iNp as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            && chkb
                                                == *(*(*CGlobals::tabr4RN.offset(iR as isize))
                                                    .offset(iNp as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                            && chkc
                                                == *(*(*CGlobals::tabr4RN.offset(iR as isize))
                                                    .offset(iNp as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                            && chkn == *mapN2n.offset(iNp as isize)
                                    {
                                        shiftorigin = 1 as ::core::ffi::c_int;
                                        break 'port_buildtabr4RN_47;
                                    } else {
                                        iNp += 1;
                                    }
                                }
                            }
                            'port_c_scope_17425: {
                                iRp = iR + 1 as ::core::ffi::c_int;
                                while iRp < CGlobals::NR {
                                    'port_c_scope_17429: {
                                        iNp = 0 as ::core::ffi::c_int;
                                        'port_buildtabr4RN_49: while iNp < CGlobals::atomnum {
                                            if chka
                                                == *(*(*CGlobals::tabr4RN.offset(iRp as isize))
                                                    .offset(iNp as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                && chkb
                                                    == *(*(*CGlobals::tabr4RN.offset(iRp as isize))
                                                        .offset(iNp as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                && chkc
                                                    == *(*(*CGlobals::tabr4RN.offset(iRp as isize))
                                                        .offset(iNp as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                && chkn == *mapN2n.offset(iNp as isize)
                                            {
                                                shiftorigin = 1 as ::core::ffi::c_int;
                                                break 'port_buildtabr4RN_49;
                                            } else {
                                                iNp += 1;
                                            }
                                        }
                                    }
                                    iRp += 1;
                                }
                            }
                        }
                        iN += 1;
                    }
                }
            }
            iR += 1;
        }
    }
    if shiftorigin == 0 as ::core::ffi::c_int {
        buildrnmap(mapN2n);
    }
    free(A as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(C as *mut ::core::ffi::c_void);
    free(tmp as *mut ::core::ffi::c_void);
    'port_c_scope_16570: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            free(*Atoms.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(Atoms as *mut ::core::ffi::c_void);
    if shiftorigin == 1 as ::core::ffi::c_int {
        'port_c_scope_16574: {
            printf(
                b"Cannot assign atoms in the reference cell properly! Could be due to more than one same atom in the reference cell!\nCheck the input file, maybe the structure is highly disordered or you need to set the reference origin by yourself!\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            CGlobals::exitcode = 1 as ::core::ffi::c_int;
            'port_c_scope_16577: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::nr {
                    free(*CGlobals::rlist.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::rlist as *mut ::core::ffi::c_void);
            'port_c_scope_16579: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR {
                    'port_c_scope_16615: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::atomnum {
                            free(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                            j += 1;
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_16580: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NR {
                    free(*CGlobals::tabr4RN.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::tabr4RN as *mut ::core::ffi::c_void);
            return;
        }
    }
}
unsafe extern "C" fn determine_kpts(
    nk: ::core::ffi::c_int,
    mut klist: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut reciplatt: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    reciplatt = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_13894: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            let fresh0 = &raw mut *reciplatt.offset(i as isize);
            *fresh0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut ::core::ffi::c_double;
            i += 1;
        }
    }
    let mut V: ::core::ffi::c_double = 2.0f64 * PI
        / (*(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            + *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
            + *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
        .offset(0 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
        .offset(1 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(2 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize));
    *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
        .offset(2 as ::core::ffi::c_int as isize) = V
        * (*(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize)
            * *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(1 as ::core::ffi::c_int as isize)
            - *(*CGlobals::unfold_abc.offset(1 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize)
                * *(*CGlobals::unfold_abc.offset(0 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize));
    let mut dis: ::core::ffi::c_double = 0.0f64;
    'port_c_scope_13906: {
        i = 0 as ::core::ffi::c_int;
        while i < nk - 1 as ::core::ffi::c_int {
            dis += sqrt(
                pow(
                    (*(*klist.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        * *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                        + (*(*klist.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                            - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            * *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize)
                        + (*(*klist.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize)
                            - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(3 as ::core::ffi::c_int as isize))
                            * *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                    2 as ::core::ffi::c_int as ::core::ffi::c_double,
                ) + pow(
                    (*(*klist.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        * *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        + (*(*klist.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                            - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            * *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                        + (*(*klist.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize)
                            - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(3 as ::core::ffi::c_int as isize))
                            * *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                    2 as ::core::ffi::c_int as ::core::ffi::c_double,
                ) + pow(
                    (*(*klist.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        * *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                        + (*(*klist.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                            - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            * *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                        + (*(*klist.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize)
                            - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                .offset(3 as ::core::ffi::c_int as isize))
                            * *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                    2 as ::core::ffi::c_int as ::core::ffi::c_double,
                ),
            );
            i += 1;
        }
    }
    CGlobals::np =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nk as size_t))
            as *mut ::core::ffi::c_int;
    if CGlobals::unfold_nkpts <= nk {
        'port_c_scope_13942: {
            'port_c_scope_14345: {
                i = 0 as ::core::ffi::c_int;
                while i < nk {
                    *CGlobals::np.offset(i as isize) = 1 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            CGlobals::totnkpts = nk;
        }
    } else {
        'port_c_scope_13943: {
            let mut intvl: ::core::ffi::c_double =
                dis / (CGlobals::unfold_nkpts - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            'port_c_scope_13945: {
                i = 0 as ::core::ffi::c_int;
                while i < nk - 1 as ::core::ffi::c_int {
                    'port_c_scope_13986: {
                        *CGlobals::np.offset(i as isize) = (sqrt(
                            pow(
                                (*(*klist.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    * *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                    + (*(*klist.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        * *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                    + (*(*klist.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        * *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(0 as ::core::ffi::c_int as isize),
                                2 as ::core::ffi::c_int as ::core::ffi::c_double,
                            ) + pow(
                                (*(*klist.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    * *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                    + (*(*klist.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        * *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                    + (*(*klist.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        * *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                2 as ::core::ffi::c_int as ::core::ffi::c_double,
                            ) + pow(
                                (*(*klist.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    * *(*reciplatt.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                    + (*(*klist.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        * *(*reciplatt.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                    + (*(*klist.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*klist.offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(3 as ::core::ffi::c_int as isize))
                                        * *(*reciplatt.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                2 as ::core::ffi::c_int as ::core::ffi::c_double,
                            ),
                        ) / intvl)
                            as ::core::ffi::c_int;
                        if *CGlobals::np.offset(i as isize) == 0 as ::core::ffi::c_int {
                            *CGlobals::np.offset(i as isize) = 1 as ::core::ffi::c_int;
                        }
                    }
                    i += 1;
                }
            }
            *CGlobals::np.offset((nk - 1 as ::core::ffi::c_int) as isize) = 1 as ::core::ffi::c_int;
            CGlobals::totnkpts = 1 as ::core::ffi::c_int;
            'port_c_scope_13948: {
                i = 0 as ::core::ffi::c_int;
                while i < nk - 1 as ::core::ffi::c_int {
                    CGlobals::totnkpts += *CGlobals::np.offset(i as isize);
                    i += 1;
                }
            }
        }
    }
    'port_c_scope_13909: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*reciplatt.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(reciplatt as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Merge_unfolding_output(
    mut file_EV: *const ::core::ffi::c_char,
    digit: ::core::ffi::c_int,
    numprocs: ::core::ffi::c_int,
) {
    let mut operate: [::core::ffi::c_char; 500] = [0; 500];
    let mut operate1: [::core::ffi::c_char; 500] = [0; 500];
    let mut operate2: [::core::ffi::c_char; 500] = [0; 500];
    let mut ID: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    sprintf(
        &raw mut operate1 as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        file_EV,
    );
    fp1 = fopen(
        &raw mut operate1 as *mut ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_22257: {
            fclose(fp1);
            remove(&raw mut operate1 as *mut ::core::ffi::c_char);
        }
    }
    'port_c_scope_22084: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_22127: {
                sprintf(
                    &raw mut operate1 as *mut ::core::ffi::c_char,
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    file_EV,
                );
                fp1 = fopen(
                    &raw mut operate1 as *mut ::core::ffi::c_char,
                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                fseek(fp1, 0 as ::core::ffi::c_long, SEEK_END);
                sprintf(
                    &raw mut operate2 as *mut ::core::ffi::c_char,
                    b"%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                    file_EV,
                    digit,
                    ID,
                );
                fp2 = fopen(
                    &raw mut operate2 as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp2 != NULL.cast() {
                    'port_c_scope_22143: {
                        'port_c_scope_22144: {
                            c = getc(fp2);
                            while c != EOF {
                                putc(c, fp1);
                                c = getc(fp2);
                            }
                        }
                        fclose(fp2);
                    }
                }
                fclose(fp1);
            }
            ID += 1;
        }
    }
    'port_c_scope_22085: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_22089: {
                sprintf(
                    &raw mut operate as *mut ::core::ffi::c_char,
                    b"%s_%0*i\0" as *const u8 as *const ::core::ffi::c_char,
                    file_EV,
                    digit,
                    ID,
                );
                remove(&raw mut operate as *mut ::core::ffi::c_char);
            }
            ID += 1;
        }
    };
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
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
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
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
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
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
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
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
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
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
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
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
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
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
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
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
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
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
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
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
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
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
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
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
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
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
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
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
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
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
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
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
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
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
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
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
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
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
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
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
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
        pub(super) static mut np_rows: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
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
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
    pub(super) static mut NR: ::core::ffi::c_int = 0;
    pub(super) static mut Norb: ::core::ffi::c_int = 0;
    pub(super) static mut natom: ::core::ffi::c_int = 0;
    pub(super) static mut nr: ::core::ffi::c_int = 0;
    pub(super) static mut Norbperatom: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut _MapR: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub(super) static mut Rlist: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut rlist: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut tabr4RN: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub(super) static mut rnmap: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub(super) static mut mapN2rn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut exitcode: ::core::ffi::c_int = 0;
    pub(super) static mut totnkpts: ::core::ffi::c_int = 0;
    pub(super) static mut np: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut mapn2N: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut num_mapn2N: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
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

// Rust-only optional test access (feature port-test-probes): a C symbol
// Port_<module>_<function> for each original external function, which keeps
// Rust module linkage above.
#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe {
    use super::*;
    #[no_mangle]
    pub unsafe extern "C" fn Port_Unfolding_Bands_c_Unfolding_Bands(
        nkpoint: ::core::ffi::c_int,
        kpoint: *mut *mut ::core::ffi::c_double,
        SpinP_switch: ::core::ffi::c_int,
        nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
        CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
    ) {
        super::Unfolding_Bands(nkpoint, kpoint, SpinP_switch, nh, ImNL, CntOLP)
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_Unfolding_Bands_c_chkr(
        a: ::core::ffi::c_int,
        b: ::core::ffi::c_int,
        c: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int {
        super::chkr(a, b, c)
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_Unfolding_Bands_c_addr(
        a: ::core::ffi::c_int,
        b: ::core::ffi::c_int,
        c: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int {
        super::addr(a, b, c)
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_Unfolding_Bands_c_insidecube(
        va: *const ::core::ffi::c_double,
        vb: *const ::core::ffi::c_double,
        vc: *const ::core::ffi::c_double,
        vatom: *const ::core::ffi::c_double,
    ) -> ::core::ffi::c_int {
        super::insidecube(va, vb, vc, vatom)
    }
    #[no_mangle]
    pub unsafe extern "C" fn Port_Unfolding_Bands_c_AddR(
        a: ::core::ffi::c_int,
        b: ::core::ffi::c_int,
        c: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int {
        super::AddR(a, b, c)
    }
}
