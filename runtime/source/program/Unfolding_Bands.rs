// Original source: source/Unfolding_Bands.c.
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
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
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
    fn Cross_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
        c: *mut ::core::ffi::c_double,
    );
    fn Dot_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Unfolding_Bands(
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ImNL: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    if SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_12074: {
            Unfolding_Bands_Col(SpinP_switch, nh, CntOLP);
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_12077: {
            Unfolding_Bands_NonCol(SpinP_switch, nh, ImNL, CntOLP);
        }
    }
}
unsafe extern "C" fn Unfolding_Bands_Col(
    mut SpinP_switch: ::core::ffi::c_int,
    mut nh: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut CntOLP: *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut coe: ::core::ffi::c_double = 0.;
    let mut a: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut b: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut c: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut K: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut r: [::core::ffi::c_double; 3] = [0.; 3];
    let mut r0: [::core::ffi::c_double; 3] = [0.; 3];
    let mut rn: ::core::ffi::c_int = 0;
    let mut rn0: ::core::ffi::c_int = 0;
    let mut kj_e: ::core::ffi::c_double = 0.;
    let mut weight: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut tmp_weight: *mut *mut *mut dcomplex = ::core::ptr::null_mut::<*mut *mut dcomplex>();
    let mut kj_v: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut order_GA: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut My_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_NZeros: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SP_Atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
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
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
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
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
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
    let mut MA: ::core::ffi::c_int = 0;
    let mut MB: ::core::ffi::c_int = 0;
    let mut MO: ::core::ffi::c_int = 0;
    let mut NO: ::core::ffi::c_int = 0;
    let mut mb: ::core::ffi::c_int = 0;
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
        'port_c_scope_37092: {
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
    set_nkpath();
    set_kpath();
    CGlobals::exitcode = 0 as ::core::ffi::c_int;
    set_atv_for_conceptual_cell(
        CGlobals::unfold_abc,
        CGlobals::unfold_origin,
        CGlobals::unfold_mapN2n,
    );
    if CGlobals::exitcode == 1 as ::core::ffi::c_int {
        'port_c_scope_36980: {
            'port_c_scope_36981: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
            'port_c_scope_36985: {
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
    coe = CGlobals::Cell_Volume / CGlobals::Cell_Volume_c;
    determine_kpts();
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
    'port_c_scope_28957: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_36872: {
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
    'port_c_scope_28959: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_36824: {
                let fresh27 = &raw mut *ko.offset(i as isize);
                *fresh27 = malloc(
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
    'port_c_scope_28962: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_36762: {
                let fresh28 = &raw mut *EIGEN.offset(j as isize);
                *fresh28 = malloc(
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
    'port_c_scope_28964: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_36676: {
                let fresh29 = &raw mut *H.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_36678: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_36682: {
                            let fresh30 = &raw mut *(*H.offset(i as isize)).offset(j as isize);
                            *fresh30 = malloc(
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
    'port_c_scope_28966: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_36629: {
                let fresh31 = &raw mut *S.offset(i as isize);
                *fresh31 = malloc(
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
    'port_c_scope_28969: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_36529: {
                let fresh32 = &raw mut *C.offset(i as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul((n + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_36531: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_36535: {
                            let fresh33 = &raw mut *(*C.offset(i as isize)).offset(j as isize);
                            *fresh33 = malloc(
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
        'port_c_scope_36321: {
            av_num = n as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_36391: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_36413: {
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
        'port_c_scope_36322: {
            'port_c_scope_36323: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_36359: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_36324: {
                ID = n;
                while ID < numprocs {
                    'port_c_scope_36328: {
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
    'port_c_scope_28979: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_36246: {
                let fresh34 = &raw mut *H1.offset(spin as isize);
                *fresh34 = malloc(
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
        'port_c_scope_36136: {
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
        'port_c_scope_36137: {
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
    'port_c_scope_28984: {
        MA = 0 as ::core::ffi::c_int;
        while MA < CGlobals::atomnum {
            'port_c_scope_36015: {
                *count_k4S.offset(MA as isize) = k;
                GA_AN = *order_GA.offset((MA + 1 as ::core::ffi::c_int) as isize);
                wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                'port_c_scope_36020: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_36024: {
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
    K = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    dtime(&raw mut SiloopTime);
    set_KGrids();
    {
        // Original shared locals written by C359: same-name raw views of their storage.
        let Nthrds = &raw mut Nthrds;
        crate::port_openmp::parallel(&|| {
            // Original C359 private bindings; the join precedes the original continuation.

            'port_c_scope_28988: {
                // Original C361-C361 race on shared Nthrds: only these original statements are serialized.
                crate::port_openmp::port_critical(|| {
                    (*Nthrds) = omp_get_num_threads();
                });
            }
        });
    }
    tmp_weight = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(Nthrds as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_28990: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_35914: {
                let fresh35 = &raw mut *tmp_weight.offset(i as isize);
                *fresh35 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::atomnum as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_35916: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum {
                        'port_c_scope_35920: {
                            let fresh36 =
                                &raw mut *(*tmp_weight.offset(i as isize)).offset(j as isize);
                            *fresh36 =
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
    'port_c_scope_28992: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            let fresh37 = &raw mut *weight.offset(i as isize);
            *fresh37 = malloc(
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
    'port_c_scope_28994: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            let fresh38 = &raw mut *kj_v.offset(j as isize);
            *fresh38 = malloc(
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
        'port_c_scope_35029: {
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
                'port_c_scope_35034: {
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
                    'port_c_scope_35061: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_35205: {
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                'port_c_scope_35207: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= Supported_MaxL {
                                        'port_c_scope_35211: {
                                            'port_c_scope_35212: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan1 as isize))
                                                    .offset(l as isize)
                                                {
                                                    'port_c_scope_35216: {
                                                        'port_c_scope_35217: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < 2 as ::core::ffi::c_int * l
                                                                + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_35221: {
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
                    'port_c_scope_35066: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::nkpath {
                            'port_c_scope_35149: {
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
                    'port_c_scope_35070: {
                        kloop = 1 as ::core::ffi::c_int;
                        while kloop <= CGlobals::totnkpts {
                            'port_c_scope_35088: {
                                fprintf(
                                    fp_EV,
                                    b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    kloop,
                                    CGlobals::totnkpts,
                                    *CGlobals::T_kGrids1.offset(kloop as isize),
                                    *CGlobals::T_kGrids2.offset(kloop as isize),
                                    *CGlobals::T_kGrids3.offset(kloop as isize),
                                );
                            }
                            kloop += 1;
                        }
                    }
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fclose(fp_EV);
                }
            } else {
                'port_c_scope_35035: {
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
        'port_c_scope_34694: {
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
                'port_c_scope_34976: {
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
                'port_c_scope_34926: {
                    printf(
                        b"Failure of saving the System.Name.unfold_orbup file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV1);
                }
            }
        }
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_34697: {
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
                'port_c_scope_34865: {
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
                'port_c_scope_34815: {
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
                'port_c_scope_34765: {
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
                'port_c_scope_34715: {
                    printf(
                        b"Failure of saving the System.Name.unfold_orbdn file.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp_EV3);
                }
            }
        }
    }
    if myid == Host_ID {
        'port_c_scope_34683: {
            generate_gnuplot_example(SpinP_switch);
        }
    }
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_34622: {
            printf(
                b" The number of selected k points is %i.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::totnkpts,
            );
            printf(b" For each path: (\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_34625: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::nkpath {
                    'port_c_scope_34641: {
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
    'port_c_scope_29035: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_34534: {
                *array_kloopi.offset(kloop as isize) = kloopi;
                *array_kloopj.offset(kloop as isize) = kloopj;
                kloopj += 1;
                if kloopj == *CGlobals::np.offset(kloopi as isize) {
                    'port_c_scope_34540: {
                        kloopi += 1;
                        kloopj = 0 as ::core::ffi::c_int;
                    }
                }
            }
            kloop += 1;
        }
    }
    'port_c_scope_29036: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_30263: {
                kloopi = *array_kloopi.offset(kloop as isize);
                kloopj = *array_kloopj.offset(kloop as isize);
                if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                    'port_c_scope_34428: {
                        if kloop == CGlobals::totnkpts {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                *CGlobals::T_kGrids1.offset(kloop as isize),
                                *CGlobals::T_kGrids2.offset(kloop as isize),
                                *CGlobals::T_kGrids3.offset(kloop as isize),
                            );
                        } else {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                *CGlobals::T_kGrids1.offset(kloop as isize),
                                *CGlobals::T_kGrids2.offset(kloop as isize),
                                *CGlobals::T_kGrids3.offset(kloop as isize),
                            );
                        }
                        fflush(CGlobals::stdout);
                    }
                }
                k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                'port_c_scope_30270: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_34365: {
                            'port_c_scope_34366: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_34370: {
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
                'port_c_scope_30272: {
                    AN = 1 as ::core::ffi::c_int;
                    while AN <= CGlobals::atomnum {
                        'port_c_scope_34078: {
                            GA_AN = *order_GA.offset(AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            Anum = *MP.offset(GA_AN as isize);
                            'port_c_scope_34083: {
                                LB_AN = 0 as ::core::ffi::c_int;
                                while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                    'port_c_scope_34087: {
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
                                        'port_c_scope_34099: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_34103: {
                                                    'port_c_scope_34104: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tnoB {
                                                            'port_c_scope_34108: {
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
                    'port_c_scope_34015: {
                        printf(
                            b"  kloop %i, k1 k2 k3 %10.6f %10.6f %10.6f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            kloop,
                            k1,
                            k2,
                            k3,
                        );
                        'port_c_scope_34017: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= n {
                                'port_c_scope_34021: {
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
                'port_c_scope_30275: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_33988: {
                            if *koS.offset(l as isize) < 0.0f64 {
                                *koS.offset(l as isize) = 1.0e-14f64;
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_30276: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        *M1.offset(l as isize) = 1.0f64 / sqrt(*koS.offset(l as isize));
                        l += 1;
                    }
                }
                'port_c_scope_30277: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_33874: {
                            'port_c_scope_33875: {
                                j1 = 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_33879: {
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
                'port_c_scope_30278: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_31959: {
                            'port_c_scope_31960: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_33821: {
                                        'port_c_scope_33822: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_33826: {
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
                            'port_c_scope_31962: {
                                AN = 1 as ::core::ffi::c_int;
                                while AN <= CGlobals::atomnum {
                                    'port_c_scope_33500: {
                                        GA_AN = *order_GA.offset(AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                        Anum = *MP.offset(GA_AN as isize);
                                        'port_c_scope_33505: {
                                            LB_AN = 0 as ::core::ffi::c_int;
                                            while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_33509: {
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
                                                    'port_c_scope_33521: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_33525: {
                                                                'port_c_scope_33526: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_33530: {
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
                            'port_c_scope_31963: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_33420: {
                                        'port_c_scope_33421: {
                                            j1 = i1 + 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_33425: {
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
                                // Original C760 private bindings; the join precedes the original continuation.
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                crate::port_openmp::port_for_static(
                                    (*is1.offset(myid as isize)) as ::core::ffi::c_long,
                                    (*ie1.offset(myid as isize)) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_31964: {
                                        j1 = port_first as ::core::ffi::c_int;
                                        while (j1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_32851: {
                                                'port_c_scope_32852: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n - 1 as ::core::ffi::c_int {
                                                        'port_c_scope_33036: {
                                                            let mut sum0: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sum1: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi0: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi1: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_33039: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_33131: {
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
                                                'port_c_scope_32853: {
                                                    while i1 <= n {
                                                        'port_c_scope_32856: {
                                                            let mut sum: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_32859: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_32903: {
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
                                // Original C802 private bindings; the join precedes the original continuation.
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                crate::port_openmp::port_for_static(
                                    (1 as ::core::ffi::c_int) as ::core::ffi::c_long,
                                    (n) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_31965: {
                                        i1 = port_first as ::core::ffi::c_int;
                                        while (i1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_32646: {
                                                'port_c_scope_32647: {
                                                    j1 = *is1.offset(myid as isize);
                                                    while j1 <= *ie1.offset(myid as isize) {
                                                        'port_c_scope_32651: {
                                                            let mut sum: ::core::ffi::c_double =
                                                                0.0f64;
                                                            let mut sumi: ::core::ffi::c_double =
                                                                0.0f64;
                                                            'port_c_scope_32654: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_32698: {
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
                            'port_c_scope_31967: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_32565: {
                                        'port_c_scope_32566: {
                                            j1 = 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_32570: {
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
                            'port_c_scope_31969: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_32416: {
                                        if *koS.offset(i1 as isize) < EV_cut0 {
                                            'port_c_scope_32508: {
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
                                            'port_c_scope_32420: {
                                                'port_c_scope_32421: {
                                                    j1 = 1 as ::core::ffi::c_int;
                                                    while j1 <= n {
                                                        'port_c_scope_32442: {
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
                            'port_c_scope_31971: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_32361: {
                                        *(*EIGEN.offset(spin as isize)).offset(i1 as isize) =
                                            *(*ko.offset(spin as isize)).offset(i1 as isize);
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_31972: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_32298: {
                                        'port_c_scope_32299: {
                                            j1 = *is1.offset(myid as isize);
                                            while j1 <= *ie1.offset(myid as isize) {
                                                'port_c_scope_32303: {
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
                            'port_c_scope_31973: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= n {
                                    'port_c_scope_32216: {
                                        'port_c_scope_32217: {
                                            j1 = i1 + 1 as ::core::ffi::c_int;
                                            while j1 <= n {
                                                'port_c_scope_32221: {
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
                                // Original C888 private bindings; the join precedes the original continuation.
                                let mut i1: ::core::ffi::c_int = 0;
                                let mut j1: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut sum: ::core::ffi::c_double = 0.;
                                let mut sumi: ::core::ffi::c_double = 0.;
                                crate::port_openmp::port_for_static(
                                    (*is1.offset(myid as isize)) as ::core::ffi::c_long,
                                    (*ie1.offset(myid as isize)) as ::core::ffi::c_long + 1,
                                    1,
                                    |port_first, port_last| 'port_c_scope_31974: {
                                        j1 = port_first as ::core::ffi::c_int;
                                        while (j1 as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_32006: {
                                                'port_c_scope_32007: {
                                                    i1 = 1 as ::core::ffi::c_int;
                                                    while i1 <= n {
                                                        'port_c_scope_32011: {
                                                            sum = 0.0f64;
                                                            sumi = 0.0f64;
                                                            'port_c_scope_32014: {
                                                                l = 1 as ::core::ffi::c_int;
                                                                while l <= n {
                                                                    'port_c_scope_32057: {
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
                *K.offset(0 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *K.offset(1 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *K.offset(2 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                iloop = 0 as ::core::ffi::c_int;
                'port_c_scope_30284: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_31728: {
                            'port_c_scope_31729: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= n {
                                    'port_c_scope_31733: {
                                        if *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                            - CGlobals::ChemP
                                            <= CGlobals::unfold_ubound
                                            && *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                                - CGlobals::ChemP
                                                >= CGlobals::unfold_lbound
                                        {
                                            'port_c_scope_31736: {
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
                'port_c_scope_30289: {
                    spin = 0 as ::core::ffi::c_int;
                    while spin <= SpinP_switch {
                        'port_c_scope_31614: {
                            'port_c_scope_31615: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= n {
                                    'port_c_scope_31619: {
                                        if *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                            - CGlobals::ChemP
                                            <= CGlobals::unfold_ubound
                                            && *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                                - CGlobals::ChemP
                                                >= CGlobals::unfold_lbound
                                        {
                                            'port_c_scope_31622: {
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
                    'port_c_scope_31494: {
                        if myid < total_iloop {
                            'port_c_scope_31582: {
                                iloop_start = myid;
                                iloop_end = iloop_start;
                            }
                        } else {
                            'port_c_scope_31583: {
                                iloop_start = 0 as ::core::ffi::c_int;
                                iloop_end = -(1 as ::core::ffi::c_int);
                            }
                        }
                    }
                } else {
                    'port_c_scope_31495: {
                        boundary_id = total_iloop % numprocs;
                        if myid < boundary_id {
                            'port_c_scope_31499: {
                                iloop_start =
                                    myid * (total_iloop / numprocs + 1 as ::core::ffi::c_int);
                                iloop_end = iloop_start + total_iloop / numprocs;
                            }
                        } else {
                            'port_c_scope_31500: {
                                iloop_start = boundary_id
                                    * (total_iloop / numprocs + 1 as ::core::ffi::c_int)
                                    + (myid - boundary_id) * (total_iloop / numprocs);
                                iloop_end =
                                    iloop_start + total_iloop / numprocs - 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                'port_c_scope_30291: {
                    iloop = iloop_start;
                    while iloop <= iloop_end {
                        'port_c_scope_30311: {
                            spin = *array_spin.offset(iloop as isize);
                            i = *array_i.offset(iloop as isize);
                            kj_e = *(*EIGEN.offset(spin as isize)).offset(i as isize)
                                - CGlobals::ChemP;
                            i1 = 1 as ::core::ffi::c_int;
                            let mut iorb: ::core::ffi::c_int = 0;
                            'port_c_scope_30317: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_31316: {
                                        iorb = 0 as ::core::ffi::c_int;
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        'port_c_scope_31319: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l <= Supported_MaxL {
                                                'port_c_scope_31323: {
                                                    'port_c_scope_31324: {
                                                        mul = 0 as ::core::ffi::c_int;
                                                        while mul
                                                            < *(*CGlobals::Spe_Num_CBasis
                                                                .offset(wan1 as isize))
                                                            .offset(l as isize)
                                                        {
                                                            'port_c_scope_31328: {
                                                                'port_c_scope_31329: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < 2
                                                                        as ::core::ffi::c_int
                                                                        * l
                                                                        + 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_31333: {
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
                            'port_c_scope_30318: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_31257: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::atomnum {
                                            'port_c_scope_31261: {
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
                            'port_c_scope_30319: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::atomnum {
                                    'port_c_scope_31214: {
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
                                // Original C1013 private bindings; the join precedes the original continuation.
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
                                let mut r: [::core::ffi::c_double; 3] = [0.; 3];
                                let mut rn: ::core::ffi::c_int = 0;
                                let mut rn0: ::core::ffi::c_int = 0;
                                let mut ii: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut MB: ::core::ffi::c_int = 0;
                                let mut mb: ::core::ffi::c_int = 0;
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
                                    |port_first, port_last| 'port_c_scope_30320: {
                                        MA = port_first as ::core::ffi::c_int;
                                        while (MA as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_30737: {
                                                index_thread = omp_get_thread_num();
                                                k = *count_k4S.offset(MA as isize);
                                                GA_AN = *order_GA.offset(
                                                    (MA + 1 as ::core::ffi::c_int) as isize,
                                                );
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                TNO1 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                'port_c_scope_30743: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_30747: {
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
                                                            rn = *(*CGlobals::mapN2rn.offset(
                                                                (Gh_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(Rn as isize);
                                                            r[0 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::atv_c
                                                                    .offset(rn as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            r[1 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::atv_c
                                                                    .offset(rn as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            r[2 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::atv_c
                                                                    .offset(rn as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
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
                                                            'port_c_scope_30758: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii
                                                                    < *CGlobals::num_mapn2N
                                                                        .offset(mb as isize)
                                                                {
                                                                    'port_c_scope_30775: {
                                                                        MB = *(*CGlobals::mapn2N
                                                                            .offset(mb as isize))
                                                                        .offset(ii as isize);
                                                                        rn0 = *(*CGlobals::mapN2rn
                                                                            .offset(MB as isize))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        r0[0 as ::core::ffi::c_int
                                                                    as usize] = *(*CGlobals::atv_c
                                                                    .offset(rn0 as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0[1 as ::core::ffi::c_int
                                                                    as usize] = *(*CGlobals::atv_c
                                                                    .offset(rn0 as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0[2 as ::core::ffi::c_int
                                                                    as usize] = *(*CGlobals::atv_c
                                                                    .offset(rn0 as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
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
                                                                        'port_c_scope_30783: {
                                                                            MO = 0 as ::core::ffi::c_int;
                                                                            while MO < TNO1 {
                                                                                'port_c_scope_30787: {
                                                                                    'port_c_scope_30788: {
                                                                                        NO = 0 as ::core::ffi::c_int;
                                                                                        while NO
                                                                                            < TNO2
                                                                                        {
                                                                                            'port_c_scope_30792: {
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
                            'port_c_scope_30321: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_30656: {
                                        'port_c_scope_30657: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::atomnum {
                                                'port_c_scope_30661: {
                                                    'port_c_scope_30662: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < *CGlobals::Norbperatom
                                                            .offset(j as isize)
                                                        {
                                                            'port_c_scope_30666: {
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
                            'port_c_scope_30323: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_30613: {
                                        'port_c_scope_30614: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::Norbperatom.offset(j as isize) {
                                                'port_c_scope_30618: {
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
                                'port_c_scope_30551: {
                                    fprintf(
                                        fp_EV,
                                        b"%f %f %10.7f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        *CGlobals::T_kdis.offset(kloop as isize),
                                        kj_e * eV2Hartree,
                                        fabs(sumallorb) / coe,
                                    );
                                }
                            } else {
                                'port_c_scope_30552: {
                                    fprintf(
                                        fp_EV2,
                                        b"%f %f %10.7f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        *CGlobals::T_kdis.offset(kloop as isize),
                                        kj_e * eV2Hartree,
                                        fabs(sumallorb) / coe,
                                    );
                                }
                            }
                            'port_c_scope_30325: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_30497: {
                                        'port_c_scope_30498: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::Norbperatom.offset(j as isize) {
                                                'port_c_scope_30502: {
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
                                'port_c_scope_30451: {
                                    fprintf(
                                        fp_EV1,
                                        b"%f %f \0" as *const u8 as *const ::core::ffi::c_char,
                                        *CGlobals::T_kdis.offset(kloop as isize),
                                        kj_e * eV2Hartree,
                                    );
                                }
                            } else {
                                'port_c_scope_30452: {
                                    fprintf(
                                        fp_EV3,
                                        b"%f %f \0" as *const u8 as *const ::core::ffi::c_char,
                                        *CGlobals::T_kdis.offset(kloop as isize),
                                        kj_e * eV2Hartree,
                                    );
                                }
                            }
                            'port_c_scope_30327: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_30354: {
                                        if spin == 0 as ::core::ffi::c_int {
                                            'port_c_scope_30357: {
                                                'port_c_scope_30400: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < *CGlobals::Norbperatom
                                                        .offset(j as isize)
                                                    {
                                                        'port_c_scope_30404: {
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
                                            'port_c_scope_30358: {
                                                'port_c_scope_30359: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < *CGlobals::Norbperatom
                                                        .offset(j as isize)
                                                    {
                                                        'port_c_scope_30363: {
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
                                'port_c_scope_30330: {
                                    fprintf(
                                        fp_EV1,
                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            } else {
                                'port_c_scope_30331: {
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
            }
            kloop += 1;
        }
    }
    if fp_EV != NULL.cast() {
        'port_c_scope_30232: {
            fd = fileno(fp_EV);
            fsync(fd);
            fclose(fp_EV);
        }
    }
    if fp_EV1 != NULL.cast() {
        'port_c_scope_30203: {
            fd = fileno(fp_EV1);
            fsync(fd);
            fclose(fp_EV1);
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int && fp_EV2 != NULL.cast() {
        'port_c_scope_30167: {
            fd = fileno(fp_EV2);
            fsync(fd);
            fclose(fp_EV2);
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int && fp_EV3 != NULL.cast() {
        'port_c_scope_30130: {
            fd = fileno(fp_EV3);
            fsync(fd);
            fclose(fp_EV3);
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID {
        'port_c_scope_29931: {
            if SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_29934: {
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
                'port_c_scope_29937: {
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
    free_atv_for_conceptual_cell();
    free_KGrids();
    free_kpath();
    free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
    free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
    free(CGlobals::np as *mut ::core::ffi::c_void);
    free(CGlobals::num_mapn2N as *mut ::core::ffi::c_void);
    free(count_k4S as *mut ::core::ffi::c_void);
    free(K as *mut ::core::ffi::c_void);
    'port_c_scope_29053: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            free(*CGlobals::mapn2N.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(CGlobals::mapn2N as *mut ::core::ffi::c_void);
    'port_c_scope_29055: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
    'port_c_scope_29057: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            free(*kj_v.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(kj_v as *mut ::core::ffi::c_void);
    'port_c_scope_29059: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_29758: {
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
    'port_c_scope_29060: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            free(*tmp_weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(tmp_weight as *mut ::core::ffi::c_void);
    'port_c_scope_29062: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            free(*weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(weight as *mut ::core::ffi::c_void);
    free(CGlobals::Norbperatom as *mut ::core::ffi::c_void);
    'port_c_scope_29065: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
    'port_c_scope_29067: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            'port_c_scope_29637: {
                free(*CGlobals::unfold_kpoint_name.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint_name as *mut ::core::ffi::c_void);
    if CGlobals::UnfoldBand_path_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_29495: {
            free(CGlobals::UnfoldBand_N_perpath as *mut ::core::ffi::c_void);
            'port_c_scope_29497: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_29569: {
                        'port_c_scope_29570: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_29585: {
                                    free(
                                        *(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::UnfoldBand_kpath.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::UnfoldBand_kpath as *mut ::core::ffi::c_void);
            'port_c_scope_29499: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_29510: {
                        'port_c_scope_29511: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_29526: {
                                    free(
                                        *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::UnfoldBand_kname.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::UnfoldBand_kname as *mut ::core::ffi::c_void);
        }
    }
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
    'port_c_scope_29082: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_29387: {
                free(*ko.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    free(koS as *mut ::core::ffi::c_void);
    'port_c_scope_29085: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_29347: {
                free(*EIGEN.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(EIGEN as *mut ::core::ffi::c_void);
    'port_c_scope_29087: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_29284: {
                'port_c_scope_29285: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_29300: {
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
    'port_c_scope_29089: {
        i = 0 as ::core::ffi::c_int;
        while i < n + 1 as ::core::ffi::c_int {
            'port_c_scope_29252: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_29092: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] {
            'port_c_scope_29179: {
                'port_c_scope_29180: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n + 1 as ::core::ffi::c_int {
                        'port_c_scope_29196: {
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
    'port_c_scope_29095: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_29138: {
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
    fflush(CGlobals::stdout);
}
unsafe extern "C" fn Unfolding_Bands_NonCol(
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
    let mut r: [::core::ffi::c_double; 3] = [0.; 3];
    let mut r0: [::core::ffi::c_double; 3] = [0.; 3];
    let mut rn: ::core::ffi::c_int = 0;
    let mut rn0: ::core::ffi::c_int = 0;
    let mut kj_e: ::core::ffi::c_double = 0.;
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
    let mut m: ::core::ffi::c_int = 0;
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
    let mut size_H1: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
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
    let mut MaxN: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut LB_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut av_num: ::core::ffi::c_double = 0.;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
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
    let mut H: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut S: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut C: *mut *mut dcomplex = ::core::ptr::null_mut::<*mut dcomplex>();
    let mut Ctmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp2: dcomplex = dcomplex { r: 0., i: 0. };
    let mut Ctmp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut kRn: ::core::ffi::c_double = 0.;
    let mut si: ::core::ffi::c_double = 0.;
    let mut co: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut SiloopTime: ::core::ffi::c_double = 0.;
    let mut EiloopTime: ::core::ffi::c_double = 0.;
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 11]; 5] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 11]; 5];
    let mut Name_Multiple: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_EV: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_EV1: *mut FILE = ::core::ptr::null_mut::<FILE>();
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
    let mut MA: ::core::ffi::c_int = 0;
    let mut MB: ::core::ffi::c_int = 0;
    let mut MO: ::core::ffi::c_int = 0;
    let mut NO: ::core::ffi::c_int = 0;
    let mut mb: ::core::ffi::c_int = 0;
    let mut dtmp: dcomplex = dcomplex { r: 0., i: 0. };
    let mut dtmp1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase1: dcomplex = dcomplex { r: 0., i: 0. };
    let mut phase2: dcomplex = dcomplex { r: 0., i: 0. };
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    digit =
        log10(numprocs as ::core::ffi::c_double) as ::core::ffi::c_int + 1 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_28789: {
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
    'port_c_scope_12175: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_28422: {
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                n = n + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    n2 = 2 as ::core::ffi::c_int * n + 2 as ::core::ffi::c_int;
    getnorbperatom();
    set_nkpath();
    set_kpath();
    CGlobals::exitcode = 0 as ::core::ffi::c_int;
    set_atv_for_conceptual_cell(
        CGlobals::unfold_abc,
        CGlobals::unfold_origin,
        CGlobals::unfold_mapN2n,
    );
    if CGlobals::exitcode == 1 as ::core::ffi::c_int {
        'port_c_scope_24884: {
            'port_c_scope_24885: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
                    i += 1;
                }
            }
            free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
            free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
            'port_c_scope_24889: {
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
    coe = CGlobals::Cell_Volume / CGlobals::Cell_Volume_c;
    determine_kpts();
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
    'port_c_scope_12194: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_23879: {
                let fresh0 = &raw mut *H.offset(j as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    S = malloc((::core::mem::size_of::<*mut dcomplex>() as size_t).wrapping_mul(n2 as size_t))
        as *mut *mut dcomplex;
    'port_c_scope_12196: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_23840: {
                let fresh1 = &raw mut *S.offset(i as isize);
                *fresh1 = malloc(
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
    'port_c_scope_12199: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_23790: {
                let fresh2 = &raw mut *C.offset(j as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(n2 as size_t),
                ) as *mut dcomplex;
            }
            j += 1;
        }
    }
    Ctmp = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12201: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_23751: {
                let fresh3 = &raw mut *Ctmp.offset(j as isize);
                *fresh3 = malloc(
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
        'port_c_scope_23501: {
            av_num = n as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_23570: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_23592: {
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
        'port_c_scope_23502: {
            'port_c_scope_23503: {
                ID = 0 as ::core::ffi::c_int;
                while ID < n {
                    'port_c_scope_23538: {
                        *is1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_23504: {
                ID = n;
                while ID < numprocs {
                    'port_c_scope_23508: {
                        *is1.offset(ID as isize) = 1 as ::core::ffi::c_int;
                        *ie1.offset(ID as isize) = -(2 as ::core::ffi::c_int);
                    }
                    ID += 1;
                }
            }
        }
    }
    'port_c_scope_12212: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_23459: {
                *is12.offset(ID as isize) =
                    2 as ::core::ffi::c_int * *is1.offset(ID as isize) - 1 as ::core::ffi::c_int;
                *ie12.offset(ID as isize) = 2 as ::core::ffi::c_int * *ie1.offset(ID as isize);
            }
            ID += 1;
        }
    }
    MaxN = 2 as ::core::ffi::c_int * n;
    if numprocs <= MaxN {
        'port_c_scope_23300: {
            av_num = MaxN as ::core::ffi::c_double / numprocs as ::core::ffi::c_double;
            'port_c_scope_23370: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_23392: {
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
        'port_c_scope_23301: {
            'port_c_scope_23302: {
                ID = 0 as ::core::ffi::c_int;
                while ID < MaxN {
                    'port_c_scope_23338: {
                        *is2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                        *ie2.offset(ID as isize) = ID + 1 as ::core::ffi::c_int;
                    }
                    ID += 1;
                }
            }
            'port_c_scope_23303: {
                ID = MaxN;
                while ID < numprocs {
                    'port_c_scope_23307: {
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
        'port_c_scope_22979: {}
    } else {
        'port_c_scope_22980: {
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
    'port_c_scope_12232: {
        MA = 0 as ::core::ffi::c_int;
        while MA < CGlobals::atomnum {
            'port_c_scope_22858: {
                *count_k4S.offset(MA as isize) = k;
                GA_AN = *order_GA.offset((MA + 1 as ::core::ffi::c_int) as isize);
                wan1 = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                TNO1 = *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                'port_c_scope_22863: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                        'port_c_scope_22867: {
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
    K = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    dtime(&raw mut SiloopTime);
    set_KGrids();
    {
        // Original shared locals written by C1608: same-name raw views of their storage.
        let Nthrds = &raw mut Nthrds;
        crate::port_openmp::parallel(&|| {
            // Original C1608 private bindings; the join precedes the original continuation.

            'port_c_scope_12236: {
                // Original C1610-C1610 race on shared Nthrds: only these original statements are serialized.
                crate::port_openmp::port_critical(|| {
                    (*Nthrds) = omp_get_num_threads();
                });
            }
        });
    }
    tmp_weight = malloc(
        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t).wrapping_mul(Nthrds as size_t),
    ) as *mut *mut *mut dcomplex;
    'port_c_scope_12238: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_20447: {
                let fresh4 = &raw mut *tmp_weight.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<*mut dcomplex>() as size_t)
                        .wrapping_mul(CGlobals::atomnum as size_t),
                ) as *mut *mut dcomplex;
                'port_c_scope_20449: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum {
                        'port_c_scope_20453: {
                            let fresh5 =
                                &raw mut *(*tmp_weight.offset(i as isize)).offset(j as isize);
                            *fresh5 =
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
    'port_c_scope_12240: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            let fresh6 = &raw mut *weight.offset(i as isize);
            *fresh6 = malloc(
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
    'port_c_scope_12242: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            let fresh7 = &raw mut *kj_v.offset(j as isize);
            *fresh7 = malloc(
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
    'port_c_scope_12244: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            let fresh8 = &raw mut *kj_v1.offset(j as isize);
            *fresh8 = malloc(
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
        'port_c_scope_19496: {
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
                'port_c_scope_19501: {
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
                    'port_c_scope_19530: {
                        Gc_AN = 1 as ::core::ffi::c_int;
                        while Gc_AN <= CGlobals::atomnum {
                            'port_c_scope_19681: {
                                wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                'port_c_scope_19683: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= Supported_MaxL {
                                        'port_c_scope_19687: {
                                            'port_c_scope_19688: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_CBasis
                                                        .offset(wan1 as isize))
                                                    .offset(l as isize)
                                                {
                                                    'port_c_scope_19692: {
                                                        'port_c_scope_19693: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < 2 as ::core::ffi::c_int * l
                                                                + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_19697: {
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
                    'port_c_scope_19536: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::nkpath {
                            'port_c_scope_19619: {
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
                    'port_c_scope_19540: {
                        kloop = 1 as ::core::ffi::c_int;
                        while kloop <= CGlobals::totnkpts {
                            'port_c_scope_19558: {
                                fprintf(
                                    fp_EV,
                                    b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    kloop,
                                    CGlobals::totnkpts,
                                    *CGlobals::T_kGrids1.offset(kloop as isize),
                                    *CGlobals::T_kGrids2.offset(kloop as isize),
                                    *CGlobals::T_kGrids3.offset(kloop as isize),
                                );
                            }
                            kloop += 1;
                        }
                    }
                    fprintf(fp_EV, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    fclose(fp_EV);
                }
            } else {
                'port_c_scope_19502: {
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
        'port_c_scope_19446: {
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
        'port_c_scope_19394: {
            printf(
                b"Failure of saving the System.Name.unfold_orbup file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fclose(fp_EV1);
        }
    }
    if myid == Host_ID {
        'port_c_scope_18973: {
            generate_gnuplot_example(SpinP_switch);
        }
    }
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_18902: {
            printf(
                b" The number of selected k points is %i.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::totnkpts,
            );
            printf(b" For each path: (\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_18905: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::nkpath {
                    'port_c_scope_18929: {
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
            fflush(CGlobals::stdout);
        }
    }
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
    'port_c_scope_12291: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_18819: {
                *array_kloopi.offset(kloop as isize) = kloopi;
                *array_kloopj.offset(kloop as isize) = kloopj;
                kloopj += 1;
                if kloopj == *CGlobals::np.offset(kloopi as isize) {
                    'port_c_scope_18825: {
                        kloopi += 1;
                        kloopj = 0 as ::core::ffi::c_int;
                    }
                }
            }
            kloop += 1;
        }
    }
    'port_c_scope_12292: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_13798: {
                kloopi = *array_kloopi.offset(kloop as isize);
                kloopj = *array_kloopj.offset(kloop as isize);
                if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                    'port_c_scope_18709: {
                        if kloop == CGlobals::totnkpts {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                *CGlobals::T_kGrids1.offset(kloop as isize),
                                *CGlobals::T_kGrids2.offset(kloop as isize),
                                *CGlobals::T_kGrids3.offset(kloop as isize),
                            );
                        } else {
                            printf(
                                b"  %3d/%3d   %10.6f %10.6f %10.6f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kloop,
                                CGlobals::totnkpts,
                                *CGlobals::T_kGrids1.offset(kloop as isize),
                                *CGlobals::T_kGrids2.offset(kloop as isize),
                                *CGlobals::T_kGrids3.offset(kloop as isize),
                            );
                        }
                        fflush(CGlobals::stdout);
                    }
                }
                k1 = *CGlobals::T_KGrids1.offset(kloop as isize);
                k2 = *CGlobals::T_KGrids2.offset(kloop as isize);
                k3 = *CGlobals::T_KGrids3.offset(kloop as isize);
                'port_c_scope_13805: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_18646: {
                            'port_c_scope_18647: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_18651: {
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
                'port_c_scope_13806: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_18601: {
                            'port_c_scope_18602: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= 2 as ::core::ffi::c_int * n {
                                    'port_c_scope_18606: {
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
                    'port_c_scope_17521: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_18087: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_18091: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_18096: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_18100: {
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
                                                'port_c_scope_18112: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_18116: {
                                                            'port_c_scope_18117: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_18121: {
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
                    'port_c_scope_17522: {
                        k = 0 as ::core::ffi::c_int;
                        'port_c_scope_17524: {
                            AN = 1 as ::core::ffi::c_int;
                            while AN <= CGlobals::atomnum {
                                'port_c_scope_17528: {
                                    GA_AN = *order_GA.offset(AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    tnoA = *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                    Anum = *MP.offset(GA_AN as isize);
                                    'port_c_scope_17533: {
                                        LB_AN = 0 as ::core::ffi::c_int;
                                        while LB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                            'port_c_scope_17537: {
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
                                                'port_c_scope_17549: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        'port_c_scope_17553: {
                                                            'port_c_scope_17554: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < tnoB {
                                                                    'port_c_scope_17558: {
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
                'port_c_scope_13808: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= n {
                        'port_c_scope_17439: {
                            'port_c_scope_17440: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= n {
                                    'port_c_scope_17444: {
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
                'port_c_scope_13810: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        'port_c_scope_17396: {
                            if *koS.offset(l as isize) < 1.0e-10f64 {
                                *koS.offset(l as isize) = 1.0e-10f64;
                            }
                        }
                        l += 1;
                    }
                }
                'port_c_scope_13811: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= n {
                        *koS.offset(l as isize) = 1.0f64 / sqrt(*koS.offset(l as isize));
                        l += 1;
                    }
                }
                crate::port_openmp::parallel(&|| {
                    // Original C1974 private bindings; the join precedes the original continuation.
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    crate::port_openmp::port_for_static(
                        (1 as ::core::ffi::c_int) as ::core::ffi::c_long,
                        (n) as ::core::ffi::c_long + 1,
                        1,
                        |port_first, port_last| 'port_c_scope_13812: {
                            i1 = port_first as ::core::ffi::c_int;
                            while (i1 as ::core::ffi::c_long) < port_last {
                                'port_c_scope_17282: {
                                    'port_c_scope_17283: {
                                        j1 = 1 as ::core::ffi::c_int;
                                        while j1 <= n {
                                            'port_c_scope_17287: {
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
                'port_c_scope_13813: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_17202: {
                            'port_c_scope_17203: {
                                j1 = i1 + 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_17207: {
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
                    // Original C2003 private bindings; the join precedes the original continuation.
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    'port_c_scope_13814: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_16837: {
                            i1 = 1 as ::core::ffi::c_int + OMPID;
                            while i1 <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_16841: {
                                    'port_c_scope_16842: {
                                        j1 = *is1.offset(myid as isize);
                                        while j1 <= *ie1.offset(myid as isize) {
                                            'port_c_scope_16846: {
                                                let mut sum_r0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r1: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i1: ::core::ffi::c_double = 0.0f64;
                                                'port_c_scope_16851: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_16931: {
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
                    // Original C2042 private bindings; the join precedes the original continuation.
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut jj1: ::core::ffi::c_int = 0;
                    let mut jj2: ::core::ffi::c_int = 0;
                    'port_c_scope_13815: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_16164: {
                            j1 = *is1.offset(myid as isize) + OMPID;
                            while j1 <= *ie1.offset(myid as isize) {
                                'port_c_scope_16168: {
                                    'port_c_scope_16169: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_16173: {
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
                                                'port_c_scope_16184: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_16342: {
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
                    // Original shared locals written by C2108: same-name raw views of their storage.
                    let j1 = &raw mut j1;
                    crate::port_openmp::parallel(&|| {
                        // Original C2108 private bindings; the join precedes the original continuation.
                        let mut i1: ::core::ffi::c_int = 0;
                        crate::port_openmp::port_for_static(
                            (1 as ::core::ffi::c_int) as ::core::ffi::c_long,
                            (2 as ::core::ffi::c_int * n) as ::core::ffi::c_long + 1,
                            1,
                            |port_first, port_last| {
                                'port_c_scope_13817: {
                                    i1 = port_first as ::core::ffi::c_int;
                                    while (i1 as ::core::ffi::c_long) < port_last {
                                        'port_c_scope_16064: {
                                            // Original C2111-C2114 race on shared j1: only these original statements are serialized.
                                            crate::port_openmp::port_critical(
                                                || 'port_c_scope_16065: {
                                                    (*j1) = 1 as ::core::ffi::c_int;
                                                    while (*j1) <= 2 as ::core::ffi::c_int * n {
                                                        'port_c_scope_16069: {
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
                'port_c_scope_13819: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= MaxN {
                        'port_c_scope_16012: {
                            *EIGEN.offset(i1 as isize) = *ko.offset(i1 as isize);
                        }
                        i1 += 1;
                    }
                }
                'port_c_scope_13820: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_15955: {
                            'port_c_scope_15956: {
                                j1 = *is2.offset(myid as isize);
                                while j1 <= *ie2.offset(myid as isize) {
                                    'port_c_scope_15960: {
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
                'port_c_scope_13821: {
                    i1 = 1 as ::core::ffi::c_int;
                    while i1 <= n {
                        'port_c_scope_15873: {
                            'port_c_scope_15874: {
                                j1 = i1 + 1 as ::core::ffi::c_int;
                                while j1 <= n {
                                    'port_c_scope_15878: {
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
                    // Original C2149 private bindings; the join precedes the original continuation.
                    let mut OMPID: ::core::ffi::c_int = 0;
                    let mut Nthrds: ::core::ffi::c_int = 0;
                    let mut Nprocs: ::core::ffi::c_int = 0;
                    let mut i1: ::core::ffi::c_int = 0;
                    let mut j1: ::core::ffi::c_int = 0;
                    let mut l: ::core::ffi::c_int = 0;
                    let mut l1: ::core::ffi::c_int = 0;
                    'port_c_scope_13822: {
                        OMPID = omp_get_thread_num();
                        Nthrds = omp_get_num_threads();
                        Nprocs = omp_get_num_procs();
                        'port_c_scope_15512: {
                            j1 = *is2.offset(myid as isize) + OMPID;
                            while j1 <= *ie2.offset(myid as isize) {
                                'port_c_scope_15516: {
                                    'port_c_scope_15517: {
                                        i1 = 1 as ::core::ffi::c_int;
                                        while i1 <= n {
                                            'port_c_scope_15521: {
                                                let mut sum_r0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i0: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_r1: ::core::ffi::c_double = 0.0f64;
                                                let mut sum_i1: ::core::ffi::c_double = 0.0f64;
                                                l1 = 0 as ::core::ffi::c_int;
                                                'port_c_scope_15527: {
                                                    l = 1 as ::core::ffi::c_int;
                                                    while l <= n {
                                                        'port_c_scope_15602: {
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
                *K.offset(0 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *K.offset(1 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *K.offset(2 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                iloop = 0 as ::core::ffi::c_int;
                'port_c_scope_13829: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_15260: {
                            if *EIGEN.offset(i as isize) - CGlobals::ChemP
                                <= CGlobals::unfold_ubound
                                && *EIGEN.offset(i as isize) - CGlobals::ChemP
                                    >= CGlobals::unfold_lbound
                            {
                                'port_c_scope_15263: {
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
                'port_c_scope_13833: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_15182: {
                            if *EIGEN.offset(i as isize) - CGlobals::ChemP
                                <= CGlobals::unfold_ubound
                                && *EIGEN.offset(i as isize) - CGlobals::ChemP
                                    >= CGlobals::unfold_lbound
                            {
                                'port_c_scope_15185: {
                                    *array_i.offset(iloop as isize) = i;
                                    iloop += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if numprocs > total_iloop {
                    'port_c_scope_15062: {
                        if myid < total_iloop {
                            'port_c_scope_15150: {
                                iloop_start = myid;
                                iloop_end = iloop_start;
                            }
                        } else {
                            'port_c_scope_15151: {
                                iloop_start = 0 as ::core::ffi::c_int;
                                iloop_end = -(1 as ::core::ffi::c_int);
                            }
                        }
                    }
                } else {
                    'port_c_scope_15063: {
                        boundary_id = total_iloop % numprocs;
                        if myid < boundary_id {
                            'port_c_scope_15067: {
                                iloop_start =
                                    myid * (total_iloop / numprocs + 1 as ::core::ffi::c_int);
                                iloop_end = iloop_start + total_iloop / numprocs;
                            }
                        } else {
                            'port_c_scope_15068: {
                                iloop_start = boundary_id
                                    * (total_iloop / numprocs + 1 as ::core::ffi::c_int)
                                    + (myid - boundary_id) * (total_iloop / numprocs);
                                iloop_end =
                                    iloop_start + total_iloop / numprocs - 1 as ::core::ffi::c_int;
                            }
                        }
                    }
                }
                'port_c_scope_13835: {
                    iloop = iloop_start;
                    while iloop <= iloop_end {
                        'port_c_scope_13853: {
                            i = *array_i.offset(iloop as isize);
                            kj_e = *EIGEN.offset(i as isize) - CGlobals::ChemP;
                            i1 = 1 as ::core::ffi::c_int;
                            let mut iorb: ::core::ffi::c_int = 0;
                            'port_c_scope_13858: {
                                Gc_AN = 1 as ::core::ffi::c_int;
                                while Gc_AN <= CGlobals::atomnum {
                                    'port_c_scope_14858: {
                                        iorb = 0 as ::core::ffi::c_int;
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        'port_c_scope_14861: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l <= Supported_MaxL {
                                                'port_c_scope_14865: {
                                                    'port_c_scope_14866: {
                                                        mul = 0 as ::core::ffi::c_int;
                                                        while mul
                                                            < *(*CGlobals::Spe_Num_CBasis
                                                                .offset(wan1 as isize))
                                                            .offset(l as isize)
                                                        {
                                                            'port_c_scope_14870: {
                                                                'port_c_scope_14871: {
                                                                    m = 0 as ::core::ffi::c_int;
                                                                    while m < 2
                                                                        as ::core::ffi::c_int
                                                                        * l
                                                                        + 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_14875: {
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
                            'port_c_scope_13859: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_14799: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::atomnum {
                                            'port_c_scope_14803: {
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
                            'port_c_scope_13860: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::atomnum {
                                    'port_c_scope_14756: {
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
                                // Original C2295 private bindings; the join precedes the original continuation.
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
                                let mut r: [::core::ffi::c_double; 3] = [0.; 3];
                                let mut rn: ::core::ffi::c_int = 0;
                                let mut rn0: ::core::ffi::c_int = 0;
                                let mut ii: ::core::ffi::c_int = 0;
                                let mut l: ::core::ffi::c_int = 0;
                                let mut MB: ::core::ffi::c_int = 0;
                                let mut mb: ::core::ffi::c_int = 0;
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
                                    |port_first, port_last| 'port_c_scope_13861: {
                                        MA = port_first as ::core::ffi::c_int;
                                        while (MA as ::core::ffi::c_long) < port_last {
                                            'port_c_scope_14171: {
                                                index_thread = omp_get_thread_num();
                                                k = *count_k4S.offset(MA as isize);
                                                GA_AN = *order_GA.offset(
                                                    (MA + 1 as ::core::ffi::c_int) as isize,
                                                );
                                                wan1 =
                                                    *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                                TNO1 =
                                                    *CGlobals::Spe_Total_CNO.offset(wan1 as isize);
                                                'port_c_scope_14177: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(GA_AN as isize)
                                                    {
                                                        'port_c_scope_14181: {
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
                                                            rn = *(*CGlobals::mapN2rn.offset(
                                                                (Gh_AN - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                            .offset(Rn as isize);
                                                            r[0 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::atv_c
                                                                    .offset(rn as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            r[1 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::atv_c
                                                                    .offset(rn as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                            r[2 as ::core::ffi::c_int as usize] =
                                                                *(*CGlobals::atv_c
                                                                    .offset(rn as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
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
                                                            'port_c_scope_14192: {
                                                                ii = 0 as ::core::ffi::c_int;
                                                                while ii
                                                                    < *CGlobals::num_mapn2N
                                                                        .offset(mb as isize)
                                                                {
                                                                    'port_c_scope_14209: {
                                                                        MB = *(*CGlobals::mapn2N
                                                                            .offset(mb as isize))
                                                                        .offset(ii as isize);
                                                                        rn0 = *(*CGlobals::mapN2rn
                                                                            .offset(MB as isize))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                        r0[0 as ::core::ffi::c_int
                                                                    as usize] = *(*CGlobals::atv_c
                                                                    .offset(rn0 as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0[1 as ::core::ffi::c_int
                                                                    as usize] = *(*CGlobals::atv_c
                                                                    .offset(rn0 as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                                        r0[2 as ::core::ffi::c_int
                                                                    as usize] = *(*CGlobals::atv_c
                                                                    .offset(rn0 as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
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
                                                                        'port_c_scope_14217: {
                                                                            MO = 0 as ::core::ffi::c_int;
                                                                            while MO < TNO1 {
                                                                                'port_c_scope_14221: {
                                                                                    'port_c_scope_14222: {
                                                                                        NO = 0 as ::core::ffi::c_int;
                                                                                        while NO
                                                                                            < TNO2
                                                                                        {
                                                                                            'port_c_scope_14226: {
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
                            'port_c_scope_13862: {
                                l = 0 as ::core::ffi::c_int;
                                while l < Nthrds {
                                    'port_c_scope_14084: {
                                        'port_c_scope_14085: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < CGlobals::atomnum {
                                                'port_c_scope_14089: {
                                                    'port_c_scope_14090: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k < *CGlobals::Norbperatom
                                                            .offset(j as isize)
                                                        {
                                                            'port_c_scope_14094: {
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
                            'port_c_scope_13864: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_14043: {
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
                                *CGlobals::T_kdis.offset(kloop as isize),
                                kj_e * eV2Hartree,
                                fabs(sumallorb) / coe,
                            );
                            'port_c_scope_13866: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_13956: {
                                        'port_c_scope_13957: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < *CGlobals::Norbperatom.offset(j as isize) {
                                                'port_c_scope_13961: {
                                                    if (*(*weight.offset(j as isize))
                                                        .offset(k as isize))
                                                    .r < 0.0f64
                                                    {
                                                        'port_c_scope_13964: {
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
                                *CGlobals::T_kdis.offset(kloop as isize),
                                kj_e * eV2Hartree,
                            );
                            'port_c_scope_13868: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::atomnum {
                                    'port_c_scope_13881: {
                                        'port_c_scope_13882: {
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
            }
            kloop += 1;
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
        'port_c_scope_13461: {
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
    free_atv_for_conceptual_cell();
    free_KGrids();
    free_kpath();
    free(CGlobals::unfold_mapN2n as *mut ::core::ffi::c_void);
    free(CGlobals::unfold_origin as *mut ::core::ffi::c_void);
    free(CGlobals::np as *mut ::core::ffi::c_void);
    free(CGlobals::num_mapn2N as *mut ::core::ffi::c_void);
    free(count_k4S as *mut ::core::ffi::c_void);
    free(K as *mut ::core::ffi::c_void);
    'port_c_scope_12306: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            free(*CGlobals::mapn2N.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(CGlobals::mapn2N as *mut ::core::ffi::c_void);
    'port_c_scope_12308: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*CGlobals::unfold_abc.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_abc as *mut ::core::ffi::c_void);
    'port_c_scope_12310: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            free(*kj_v.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(kj_v as *mut ::core::ffi::c_void);
    'port_c_scope_12312: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::atomnum {
            free(*kj_v1.offset(j as isize) as *mut ::core::ffi::c_void);
            j += 1;
        }
    }
    free(kj_v1 as *mut ::core::ffi::c_void);
    'port_c_scope_12314: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            'port_c_scope_12987: {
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
    'port_c_scope_12315: {
        i = 0 as ::core::ffi::c_int;
        while i < Nthrds {
            free(*tmp_weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(tmp_weight as *mut ::core::ffi::c_void);
    'port_c_scope_12317: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            free(*weight.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(weight as *mut ::core::ffi::c_void);
    free(CGlobals::Norbperatom as *mut ::core::ffi::c_void);
    'port_c_scope_12320: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            free(*CGlobals::unfold_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint as *mut ::core::ffi::c_void);
    'port_c_scope_12322: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
            'port_c_scope_12863: {
                free(*CGlobals::unfold_kpoint_name.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::unfold_kpoint_name as *mut ::core::ffi::c_void);
    if CGlobals::UnfoldBand_path_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_12715: {
            free(CGlobals::UnfoldBand_N_perpath as *mut ::core::ffi::c_void);
            'port_c_scope_12717: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_12792: {
                        'port_c_scope_12793: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_12808: {
                                    free(
                                        *(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::UnfoldBand_kpath.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::UnfoldBand_kpath as *mut ::core::ffi::c_void);
            'port_c_scope_12719: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_12731: {
                        'port_c_scope_12732: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_12747: {
                                    free(
                                        *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::UnfoldBand_kname.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::UnfoldBand_kname as *mut ::core::ffi::c_void);
        }
    }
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
    'port_c_scope_12352: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_12505: {
                free(*H.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(H as *mut ::core::ffi::c_void);
    'port_c_scope_12354: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            'port_c_scope_12474: {
                free(*S.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(S as *mut ::core::ffi::c_void);
    free(M1 as *mut ::core::ffi::c_void);
    'port_c_scope_12357: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_12437: {
                free(*C.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(C as *mut ::core::ffi::c_void);
    'port_c_scope_12359: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_12405: {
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
    'port_c_scope_28472: {
        i = 1 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_28685: {
                flag = 0 as ::core::ffi::c_int;
                'port_c_scope_28687: {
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
                    'port_c_scope_28690: {
                        *tmp_mapN2n.offset(i as isize) = k;
                        k += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::natom = k;
    'port_c_scope_28474: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_28656: {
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
    'port_c_scope_28477: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            'port_c_scope_28586: {
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_28588: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::atomnum {
                        'port_c_scope_28601: {
                            if j == *mapN2n.offset(i as isize) {
                                'port_c_scope_28604: {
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
    'port_c_scope_28479: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            'port_c_scope_28543: {
                let fresh26 = &raw mut *CGlobals::mapn2N.offset(j as isize);
                *fresh26 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(*CGlobals::num_mapn2N.offset(j as isize) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            j += 1;
        }
    }
    'port_c_scope_28480: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::natom {
            'port_c_scope_28484: {
                k = 0 as ::core::ffi::c_int;
                'port_c_scope_28486: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::atomnum {
                        'port_c_scope_28490: {
                            if j == *mapN2n.offset(i as isize) {
                                'port_c_scope_28493: {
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
    'port_c_scope_38977: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            let fresh39 = &raw mut *inv.offset(i as isize);
            *fresh39 = malloc(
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
    'port_c_scope_38987: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_39097: {
                j = 0 as ::core::ffi::c_int;
                while j < 3 as ::core::ffi::c_int {
                    *(*S.offset(i as isize)).offset(j as isize) = 0.0f64;
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_38988: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_39031: {
                j = 0 as ::core::ffi::c_int;
                while j < 3 as ::core::ffi::c_int {
                    'port_c_scope_39035: {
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
    'port_c_scope_38989: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            free(*inv.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(inv as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn dot(
    mut v1: *const ::core::ffi::c_double,
    mut v2: *const ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut dotsum: ::core::ffi::c_double = 0.0f64;
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_14434: {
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
    'port_c_scope_28296: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_28359: {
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
    'port_c_scope_28301: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_28313: {
                *Ibegin.offset(i as isize) = CGlobals::Norb;
                CGlobals::Norb += *CGlobals::Norbperatom.offset(i as isize);
            }
            i += 1;
        }
    }
    free(Ibegin as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn set_tabr4RN(
    mut tabr4RN: *mut *mut *mut ::core::ffi::c_int,
    mut auto_origin: *mut ::core::ffi::c_double,
    mut mergin: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut flag_shift_lattice: ::core::ffi::c_int = 0;
    let mut max_tabr4RN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut tmpxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut diff: ::core::ffi::c_double = 0.;
    let mut tmp_flag_shift_lattice: [::core::ffi::c_int; 4] = [0; 4];
    flag_shift_lattice = 0 as ::core::ffi::c_int;
    max_tabr4RN = 0 as ::core::ffi::c_int;
    'port_c_scope_26485: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_26525: {
                'port_c_scope_26526: {
                    Rn = 0 as ::core::ffi::c_int;
                    while Rn < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                        'port_c_scope_26530: {
                            'port_c_scope_26531: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_26859: {
                                        tmpxyz[i as usize] = *(*CGlobals::Gxyz
                                            .offset(GA_AN as isize))
                                        .offset(i as isize)
                                            - *auto_origin.offset(i as isize);
                                        'port_c_scope_26861: {
                                            j = 1 as ::core::ffi::c_int;
                                            while j <= 3 as ::core::ffi::c_int {
                                                'port_c_scope_26865: {
                                                    tmpxyz[i as usize] += *(*CGlobals::atv_ijk
                                                        .offset(Rn as isize))
                                                    .offset(j as isize)
                                                        as ::core::ffi::c_double
                                                        * CGlobals::tv[j as usize][i as usize];
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_26532: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_26629: {
                                        tmp_flag_shift_lattice[j as usize] =
                                            0 as ::core::ffi::c_int;
                                        tmp[j as usize] = Dot_Product(
                                            &raw mut tmpxyz as *mut ::core::ffi::c_double,
                                            &raw mut *(&raw mut CGlobals::rtv_c
                                                as *mut [::core::ffi::c_double; 4])
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_double,
                                        ) * 0.5f64
                                            / PI;
                                        if tmp[j as usize] < 0.0f64 {
                                            'port_c_scope_26634: {
                                                *(*(*tabr4RN.offset(
                                                    (GA_AN - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(Rn as isize))
                                                .offset((j - 1 as ::core::ffi::c_int) as isize) =
                                                    tmp[j as usize] as ::core::ffi::c_int
                                                        - 1 as ::core::ffi::c_int;
                                                diff = fabs(
                                                    tmp[j as usize]
                                                        - tmp[j as usize] as ::core::ffi::c_int
                                                            as ::core::ffi::c_double
                                                        + 1.0f64,
                                                );
                                                if diff < *mergin.offset(j as isize)
                                                    || 1.0f64 - diff < *mergin.offset(j as isize)
                                                {
                                                    'port_c_scope_26724: {
                                                        tmp_flag_shift_lattice[j as usize] =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_26635: {
                                                *(*(*tabr4RN.offset(
                                                    (GA_AN - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(Rn as isize))
                                                .offset((j - 1 as ::core::ffi::c_int) as isize) =
                                                    tmp[j as usize] as ::core::ffi::c_int;
                                                diff = fabs(
                                                    tmp[j as usize]
                                                        - tmp[j as usize] as ::core::ffi::c_int
                                                            as ::core::ffi::c_double,
                                                );
                                                if diff < *mergin.offset(j as isize)
                                                    || 1.0f64 - diff < *mergin.offset(j as isize)
                                                {
                                                    'port_c_scope_26640: {
                                                        tmp_flag_shift_lattice[j as usize] =
                                                            1 as ::core::ffi::c_int;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            if 3 as ::core::ffi::c_int
                                == tmp_flag_shift_lattice[1 as ::core::ffi::c_int as usize]
                                    + tmp_flag_shift_lattice[2 as ::core::ffi::c_int as usize]
                                    + tmp_flag_shift_lattice[3 as ::core::ffi::c_int as usize]
                            {
                                'port_c_scope_26601: {
                                    flag_shift_lattice = 1 as ::core::ffi::c_int;
                                }
                            }
                            'port_c_scope_26534: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_26538: {
                                        if max_tabr4RN
                                            < abs(*(*(*tabr4RN.offset(
                                                (GA_AN - 1 as ::core::ffi::c_int) as isize,
                                            ))
                                            .offset(Rn as isize))
                                            .offset((j - 1 as ::core::ffi::c_int) as isize))
                                        {
                                            'port_c_scope_26541: {
                                                max_tabr4RN = abs(*(*(*tabr4RN.offset(
                                                    (GA_AN - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(Rn as isize))
                                                .offset((j - 1 as ::core::ffi::c_int) as isize));
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                        }
                        Rn += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    CGlobals::CpyCell_c = max_tabr4RN;
    CGlobals::TCpyCell_c = (2 as ::core::ffi::c_int * CGlobals::CpyCell_c
        + 1 as ::core::ffi::c_int)
        * (2 as ::core::ffi::c_int * CGlobals::CpyCell_c + 1 as ::core::ffi::c_int)
        * (2 as ::core::ffi::c_int * CGlobals::CpyCell_c + 1 as ::core::ffi::c_int);
    return flag_shift_lattice;
}
unsafe extern "C" fn set_atv_for_conceptual_cell(
    mut lattice: *mut *mut ::core::ffi::c_double,
    mut origin: *mut ::core::ffi::c_double,
    mut mapN2n: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut di: ::core::ffi::c_double = 0.;
    let mut dj: ::core::ffi::c_double = 0.;
    let mut dk: ::core::ffi::c_double = 0.;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut ga_an: ::core::ffi::c_int = 0;
    let mut Rn: ::core::ffi::c_int = 0;
    let mut rn: ::core::ffi::c_int = 0;
    let mut Rn2: ::core::ffi::c_int = 0;
    let mut rn2: ::core::ffi::c_int = 0;
    let mut flag_shift_lattice: ::core::ffi::c_int = 0;
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut disp_origin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut auto_origin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut mergin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut CellV: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    CGlobals::tv_c[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(0 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(0 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(1 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(1 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(2 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(2 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize);
    CGlobals::tv_c[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        *(*lattice.offset(2 as ::core::ffi::c_int as isize))
            .offset(2 as ::core::ffi::c_int as isize);
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CGlobals::Cell_Volume_c = CellV;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CGlobals::rtv_c[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv_c[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv_c[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CGlobals::rtv_c[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv_c[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv_c[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv_c as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CGlobals::rtv_c[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv_c[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv_c[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    auto_origin[1 as ::core::ffi::c_int as usize] = (CGlobals::tv
        [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
        * 0.5f64;
    auto_origin[2 as ::core::ffi::c_int as usize] = (CGlobals::tv
        [1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
        * 0.5f64;
    auto_origin[3 as ::core::ffi::c_int as usize] = (CGlobals::tv
        [1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
        * 0.5f64;
    auto_origin[1 as ::core::ffi::c_int as usize] = auto_origin[1 as ::core::ffi::c_int as usize]
        - (CGlobals::tv_c[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            + CGlobals::tv_c[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            + CGlobals::tv_c[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize])
            * 0.5f64;
    auto_origin[2 as ::core::ffi::c_int as usize] = auto_origin[2 as ::core::ffi::c_int as usize]
        - (CGlobals::tv_c[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            + CGlobals::tv_c[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            + CGlobals::tv_c[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize])
            * 0.5f64;
    auto_origin[3 as ::core::ffi::c_int as usize] = auto_origin[3 as ::core::ffi::c_int as usize]
        - (CGlobals::tv_c[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            + CGlobals::tv_c[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            + CGlobals::tv_c[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize])
            * 0.5f64;
    disp_origin[0 as ::core::ffi::c_int as usize] = 0.1f64;
    'port_c_scope_25049: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_27167: {
                disp_origin[i as usize] = disp_origin[0 as ::core::ffi::c_int as usize];
                auto_origin[i as usize] = auto_origin[i as usize] - disp_origin[i as usize];
            }
            i += 1;
        }
    }
    'port_c_scope_25050: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_27132: {
                mergin[i as usize] = Dot_Product(
                    &raw mut disp_origin as *mut ::core::ffi::c_double,
                    &raw mut *(&raw mut CGlobals::rtv_c as *mut [::core::ffi::c_double; 4])
                        .offset(i as isize) as *mut ::core::ffi::c_double,
                ) * 0.5f64
                    / PI
                    * 0.5f64;
            }
            i += 1;
        }
    }
    CGlobals::tabr4RN = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_25052: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_27055: {
                let fresh12 = &raw mut *CGlobals::tabr4RN.offset(i as isize);
                *fresh12 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_27057: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                        'port_c_scope_27061: {
                            let fresh13 = &raw mut *(*CGlobals::tabr4RN.offset(i as isize))
                                .offset(j as isize);
                            *fresh13 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if CGlobals::flag_unfold_origin == 1 as ::core::ffi::c_int {
        'port_c_scope_26447: {
            'port_c_scope_27010: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_27026: {
                        auto_origin[(i + 1 as ::core::ffi::c_int) as usize] =
                            *origin.offset(i as isize);
                    }
                    i += 1;
                }
            }
            flag_shift_lattice = set_tabr4RN(
                CGlobals::tabr4RN,
                &raw mut auto_origin as *mut ::core::ffi::c_double,
                &raw mut mergin as *mut ::core::ffi::c_double,
            );
        }
    } else {
        'port_c_scope_26448: {
            flag_shift_lattice = set_tabr4RN(
                CGlobals::tabr4RN,
                &raw mut auto_origin as *mut ::core::ffi::c_double,
                &raw mut mergin as *mut ::core::ffi::c_double,
            );
            if flag_shift_lattice == 1 as ::core::ffi::c_int {
                'port_c_scope_26962: {
                    'port_c_scope_26963: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_26967: {
                                auto_origin[i as usize] =
                                    auto_origin[i as usize] - disp_origin[i as usize];
                            }
                            i += 1;
                        }
                    }
                }
            }
            if flag_shift_lattice == 1 as ::core::ffi::c_int {
                'port_c_scope_26453: {
                    flag_shift_lattice = set_tabr4RN(
                        CGlobals::tabr4RN,
                        &raw mut auto_origin as *mut ::core::ffi::c_double,
                        &raw mut mergin as *mut ::core::ffi::c_double,
                    );
                }
            }
        }
    }
    if flag_shift_lattice == 1 as ::core::ffi::c_int {
        'port_c_scope_26364: {
            if myid == Host_ID {
                'port_c_scope_26367: {
                    printf(
                        b"Failed in set auto_origin.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Cannot assign atoms in the reference cell properly! Could be due to more than one same atom in the reference cell!\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check the input file, maybe the structure is highly disordered or you need to set the reference origin by yourself!\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    if CGlobals::flag_unfold_origin == 1 as ::core::ffi::c_int {
                        'port_c_scope_26373: {
                            printf(
                                b"unfold_origin = %f %f %f \n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                *origin.offset(0 as ::core::ffi::c_int as isize),
                                *origin.offset(1 as ::core::ffi::c_int as isize),
                                *origin.offset(2 as ::core::ffi::c_int as isize),
                            );
                        }
                    } else {
                        'port_c_scope_26374: {
                            printf(
                                b"auto_origin = %f %f %f \n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                auto_origin[1 as ::core::ffi::c_int as usize],
                                auto_origin[2 as ::core::ffi::c_int as usize],
                                auto_origin[3 as ::core::ffi::c_int as usize],
                            );
                        }
                    }
                }
            }
        }
    }
    CGlobals::atv_c = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::TCpyCell_c + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_25056: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell_c + 1 as ::core::ffi::c_int {
            'port_c_scope_26322: {
                let fresh14 = &raw mut *CGlobals::atv_c.offset(i as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::atv_c_ijk = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::TCpyCell_c + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_25058: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell_c + 1 as ::core::ffi::c_int {
            'port_c_scope_26278: {
                let fresh15 = &raw mut *CGlobals::atv_c_ijk.offset(i as isize);
                *fresh15 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    num = 2 as ::core::ffi::c_int * CGlobals::CpyCell_c + 4 as ::core::ffi::c_int;
    CGlobals::ratv_c = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(num as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_25061: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_26198: {
                let fresh16 = &raw mut *CGlobals::ratv_c.offset(i as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(num as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_26200: {
                    j = 0 as ::core::ffi::c_int;
                    while j < num {
                        'port_c_scope_26204: {
                            let fresh17 =
                                &raw mut *(*CGlobals::ratv_c.offset(i as isize)).offset(j as isize);
                            *fresh17 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(num as size_t),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    rn = 1 as ::core::ffi::c_int;
    di = -(CGlobals::CpyCell_c + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    'port_c_scope_25064: {
        i = -CGlobals::CpyCell_c;
        while i <= CGlobals::CpyCell_c {
            'port_c_scope_25791: {
                di = di + 1.0f64;
                dj = -(CGlobals::CpyCell_c + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
                'port_c_scope_25794: {
                    j = -CGlobals::CpyCell_c;
                    while j <= CGlobals::CpyCell_c {
                        'port_c_scope_25798: {
                            dj = dj + 1.0f64;
                            dk = -(CGlobals::CpyCell_c + 1 as ::core::ffi::c_int)
                                as ::core::ffi::c_double;
                            'port_c_scope_25801: {
                                k = -CGlobals::CpyCell_c;
                                while k <= CGlobals::CpyCell_c {
                                    'port_c_scope_25805: {
                                        dk = dk + 1.0f64;
                                        if i == 0 as ::core::ffi::c_int
                                            && j == 0 as ::core::ffi::c_int
                                            && k == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_25809: {
                                                *(*CGlobals::atv_c
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) = 0.0f64;
                                                *(*CGlobals::atv_c
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) = 0.0f64;
                                                *(*CGlobals::atv_c
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize) = 0.0f64;
                                                *(*CGlobals::atv_c_ijk
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                    0 as ::core::ffi::c_int;
                                                *(*CGlobals::atv_c_ijk
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                    0 as ::core::ffi::c_int;
                                                *(*CGlobals::atv_c_ijk
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize) =
                                                    0 as ::core::ffi::c_int;
                                                *(*(*CGlobals::ratv_c
                                                    .offset((i + CGlobals::CpyCell_c) as isize))
                                                .offset((j + CGlobals::CpyCell_c) as isize))
                                                .offset((k + CGlobals::CpyCell_c) as isize) =
                                                    0 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_25810: {
                                                *(*CGlobals::atv_c.offset(rn as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) = di
                                                    * CGlobals::tv_c
                                                        [1 as ::core::ffi::c_int as usize]
                                                        [1 as ::core::ffi::c_int as usize]
                                                    + dj * CGlobals::tv_c
                                                        [2 as ::core::ffi::c_int as usize]
                                                        [1 as ::core::ffi::c_int as usize]
                                                    + dk * CGlobals::tv_c
                                                        [3 as ::core::ffi::c_int as usize]
                                                        [1 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::atv_c.offset(rn as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) = di
                                                    * CGlobals::tv_c
                                                        [1 as ::core::ffi::c_int as usize]
                                                        [2 as ::core::ffi::c_int as usize]
                                                    + dj * CGlobals::tv_c
                                                        [2 as ::core::ffi::c_int as usize]
                                                        [2 as ::core::ffi::c_int as usize]
                                                    + dk * CGlobals::tv_c
                                                        [3 as ::core::ffi::c_int as usize]
                                                        [2 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::atv_c.offset(rn as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) = di
                                                    * CGlobals::tv_c
                                                        [1 as ::core::ffi::c_int as usize]
                                                        [3 as ::core::ffi::c_int as usize]
                                                    + dj * CGlobals::tv_c
                                                        [2 as ::core::ffi::c_int as usize]
                                                        [3 as ::core::ffi::c_int as usize]
                                                    + dk * CGlobals::tv_c
                                                        [3 as ::core::ffi::c_int as usize]
                                                        [3 as ::core::ffi::c_int as usize];
                                                *(*CGlobals::atv_c_ijk.offset(rn as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) = i;
                                                *(*CGlobals::atv_c_ijk.offset(rn as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) = j;
                                                *(*CGlobals::atv_c_ijk.offset(rn as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) = k;
                                                *(*(*CGlobals::ratv_c
                                                    .offset((i + CGlobals::CpyCell_c) as isize))
                                                .offset((j + CGlobals::CpyCell_c) as isize))
                                                .offset((k + CGlobals::CpyCell_c) as isize) = rn;
                                                rn = rn + 1 as ::core::ffi::c_int;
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
            i += 1;
        }
    }
    CGlobals::mapN2rn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_25066: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_25749: {
                let fresh18 = &raw mut *CGlobals::mapN2rn.offset(i as isize);
                *fresh18 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_25067: {
        GA_AN = 1 as ::core::ffi::c_int;
        while GA_AN <= CGlobals::atomnum {
            'port_c_scope_25612: {
                'port_c_scope_25613: {
                    Rn = 0 as ::core::ffi::c_int;
                    while Rn < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                        'port_c_scope_25617: {
                            l1 = *(*(*CGlobals::tabr4RN
                                .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                            .offset(Rn as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                            l2 = *(*(*CGlobals::tabr4RN
                                .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                            .offset(Rn as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                            l3 = *(*(*CGlobals::tabr4RN
                                .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                            .offset(Rn as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                            rn = *(*(*CGlobals::ratv_c
                                .offset((l1 + CGlobals::CpyCell_c) as isize))
                            .offset((l2 + CGlobals::CpyCell_c) as isize))
                            .offset((l3 + CGlobals::CpyCell_c) as isize);
                            ga_an = *mapN2n.offset((GA_AN - 1 as ::core::ffi::c_int) as isize)
                                + 1 as ::core::ffi::c_int;
                            *(*CGlobals::mapN2rn
                                .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                            .offset(Rn as isize) = rn;
                        }
                        Rn += 1;
                    }
                }
            }
            GA_AN += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_25251: {
            'port_c_scope_25252: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::natom {
                    'port_c_scope_25256: {
                        'port_c_scope_25257: {
                            k = 0 as ::core::ffi::c_int;
                            while k < *CGlobals::num_mapn2N.offset(j as isize) {
                                'port_c_scope_25261: {
                                    GA_AN = *(*CGlobals::mapn2N.offset(j as isize))
                                        .offset(k as isize)
                                        + 1 as ::core::ffi::c_int;
                                    'port_c_scope_25263: {
                                        Rn = 0 as ::core::ffi::c_int;
                                        while Rn < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                                            'port_c_scope_25267: {
                                                rn = *(*CGlobals::mapN2rn.offset(
                                                    (GA_AN - 1 as ::core::ffi::c_int) as isize,
                                                ))
                                                .offset(Rn as isize);
                                                'port_c_scope_25269: {
                                                    i = k + 1 as ::core::ffi::c_int;
                                                    while i < *CGlobals::num_mapn2N
                                                        .offset(j as isize)
                                                    {
                                                        'port_c_scope_25273: {
                                                            'port_c_scope_25274: {
                                                                Rn2 = Rn + 1 as ::core::ffi::c_int;
                                                                while Rn2
                                                                    < CGlobals::TCpyCell
                                                                        + 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_25278: {
                                                                        rn2 = *(*CGlobals::mapN2rn
                                                                            .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(Rn2 as isize);
                                                                        if rn == rn2 {
                                                                            'port_c_scope_25282: {
                                                                                printf(
                                                                                    b"Cannot assign atoms in the reference cell properly! Could be due to more than one same atom in the reference cell!\n\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                                fflush(CGlobals::stdout);
                                                                                printf(
                                                                                    b"Check the input file, maybe the structure is highly disordered or you need to set the reference origin by yourself!\n\n\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                                fflush(CGlobals::stdout);
                                                                                printf(
                                                                                    b"GA_AN, Rn, Rn2, rn = %d %d %d %d\n\0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    GA_AN,
                                                                                    Rn,
                                                                                    Rn2,
                                                                                    rn,
                                                                                );
                                                                                fflush(CGlobals::stdout);
                                                                                l1 = *(*(*CGlobals::tabr4RN
                                                                                    .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(Rn as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize);
                                                                                l2 = *(*(*CGlobals::tabr4RN
                                                                                    .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(Rn as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                                l3 = *(*(*CGlobals::tabr4RN
                                                                                    .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(Rn as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                                printf(
                                                                                    b"GA_AN, Rn, rn, l1, l2, l3= %d %d %d %d %d %d\n\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    GA_AN,
                                                                                    Rn,
                                                                                    rn,
                                                                                    l1,
                                                                                    l2,
                                                                                    l3,
                                                                                );
                                                                                fflush(CGlobals::stdout);
                                                                                l1 = *(*(*CGlobals::tabr4RN
                                                                                    .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(Rn2 as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize);
                                                                                l2 = *(*(*CGlobals::tabr4RN
                                                                                    .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(Rn2 as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                                                l3 = *(*(*CGlobals::tabr4RN
                                                                                    .offset((GA_AN - 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(Rn2 as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                                                printf(
                                                                                    b"GA_AN, Rn2, rn2, l1, l2, l3= %d %d %d %d %d %d\n\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                    GA_AN,
                                                                                    Rn2,
                                                                                    rn2,
                                                                                    l1,
                                                                                    l2,
                                                                                    l3,
                                                                                );
                                                                                fflush(CGlobals::stdout);
                                                                                CGlobals::exitcode = 1 as ::core::ffi::c_int;
                                                                            }
                                                                        }
                                                                    }
                                                                    Rn2 += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            Rn += 1;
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
    }
    'port_c_scope_25069: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_25212: {
                j = 0 as ::core::ffi::c_int;
                while j < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
                    free(*(*CGlobals::tabr4RN.offset(i as isize)).offset(j as isize)
                        as *mut ::core::ffi::c_void);
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_25070: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            free(*CGlobals::tabr4RN.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(CGlobals::tabr4RN as *mut ::core::ffi::c_void);
    'port_c_scope_25072: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell_c + 1 as ::core::ffi::c_int {
            'port_c_scope_25157: {
                free(*CGlobals::atv_c_ijk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::atv_c_ijk as *mut ::core::ffi::c_void);
    num = 2 as ::core::ffi::c_int * CGlobals::CpyCell_c + 4 as ::core::ffi::c_int;
    'port_c_scope_25075: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_25087: {
                'port_c_scope_25088: {
                    j = 0 as ::core::ffi::c_int;
                    while j < num {
                        'port_c_scope_25104: {
                            free(*(*CGlobals::ratv_c.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::ratv_c.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ratv_c as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_atv_for_conceptual_cell() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    'port_c_scope_13389: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell_c + 1 as ::core::ffi::c_int {
            'port_c_scope_13434: {
                free(*CGlobals::atv_c.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::atv_c as *mut ::core::ffi::c_void);
    'port_c_scope_13391: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum {
            'port_c_scope_13403: {
                free(*CGlobals::mapN2rn.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::mapN2rn as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn set_nkpath() {
    if CGlobals::UnfoldBand_path_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_28267: {
            CGlobals::nkpath = CGlobals::unfold_Nkpoint - 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::UnfoldBand_path_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_28270: {
            CGlobals::nkpath = CGlobals::UnfoldBand_Nkpath;
        }
    }
}
unsafe extern "C" fn set_kpath() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    CGlobals::kpath = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_27870: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_28160: {
                let fresh19 = &raw mut *CGlobals::kpath.offset(i as isize);
                *fresh19 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_28162: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_28166: {
                            let fresh20 =
                                &raw mut *(*CGlobals::kpath.offset(i as isize)).offset(j as isize);
                            *fresh20 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(4 as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_28168: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 4 as ::core::ffi::c_int {
                                    *(*(*CGlobals::kpath.offset(i as isize)).offset(j as isize))
                                        .offset(k as isize) = 0.0f64;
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
    CGlobals::kname = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul((CGlobals::nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_char;
    'port_c_scope_27872: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_28116: {
                let fresh21 = &raw mut *CGlobals::kname.offset(i as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    if CGlobals::UnfoldBand_path_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_27875: {
            'port_c_scope_28001: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::nkpath {
                    'port_c_scope_28005: {
                        'port_c_scope_28006: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_28044: {
                                    *(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(j as isize) = *(*CGlobals::unfold_kpoint
                                        .offset((i - 1 as ::core::ffi::c_int) as isize))
                                    .offset(j as isize);
                                    *(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(j as isize) = *(*CGlobals::unfold_kpoint
                                        .offset(i as isize))
                                    .offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                        let fresh22 = &raw mut *(*CGlobals::kname.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        *fresh22 = *CGlobals::unfold_kpoint_name
                            .offset((i - 1 as ::core::ffi::c_int) as isize);
                        let fresh23 = &raw mut *(*CGlobals::kname.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        *fresh23 = *CGlobals::unfold_kpoint_name.offset(i as isize);
                    }
                    i += 1;
                }
            }
        }
    } else if CGlobals::UnfoldBand_path_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_27878: {
            'port_c_scope_27879: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::nkpath {
                    'port_c_scope_27883: {
                        'port_c_scope_27884: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_27927: {
                                    *(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(j as isize) = *(*(*CGlobals::UnfoldBand_kpath
                                        .offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(j as isize);
                                    *(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(j as isize) = *(*(*CGlobals::UnfoldBand_kpath
                                        .offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                        let fresh24 = &raw mut *(*CGlobals::kname.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        *fresh24 = *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        let fresh25 = &raw mut *(*CGlobals::kname.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        *fresh25 = *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                    }
                    i += 1;
                }
            }
        }
    }
}
unsafe extern "C" fn free_kpath() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    'port_c_scope_13187: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_13236: {
                'port_c_scope_13237: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_13252: {
                            free(*(*CGlobals::kpath.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::kpath.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::kpath as *mut ::core::ffi::c_void);
    'port_c_scope_13189: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_13201: {
                free(*CGlobals::kname.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::kname as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn determine_kpts() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut dis: ::core::ffi::c_double = 0.0f64;
    'port_c_scope_24022: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::nkpath {
            dis += sqrt(
                pow(
                    (*(*(*CGlobals::kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                        - *(*(*CGlobals::kpath.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                        * CGlobals::rtv_c[1 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                        + (*(*(*CGlobals::kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                            - *(*(*CGlobals::kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            * CGlobals::rtv_c[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                        + (*(*(*CGlobals::kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                            - *(*(*CGlobals::kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize))
                            * CGlobals::rtv_c[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize],
                    2 as ::core::ffi::c_int as ::core::ffi::c_double,
                ) + pow(
                    (*(*(*CGlobals::kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                        - *(*(*CGlobals::kpath.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                        * CGlobals::rtv_c[1 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                        + (*(*(*CGlobals::kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                            - *(*(*CGlobals::kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            * CGlobals::rtv_c[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                        + (*(*(*CGlobals::kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                            - *(*(*CGlobals::kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize))
                            * CGlobals::rtv_c[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize],
                    2 as ::core::ffi::c_int as ::core::ffi::c_double,
                ) + pow(
                    (*(*(*CGlobals::kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                        - *(*(*CGlobals::kpath.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                        * CGlobals::rtv_c[1 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                        + (*(*(*CGlobals::kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                            - *(*(*CGlobals::kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                            * CGlobals::rtv_c[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                        + (*(*(*CGlobals::kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                            - *(*(*CGlobals::kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize))
                            * CGlobals::rtv_c[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize],
                    2 as ::core::ffi::c_int as ::core::ffi::c_double,
                ),
            );
            i += 1;
        }
    }
    CGlobals::np = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    *CGlobals::np.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    if CGlobals::unfold_nkpts <= CGlobals::nkpath {
        'port_c_scope_24027: {
            'port_c_scope_24468: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::nkpath {
                    *CGlobals::np.offset(i as isize) = 2 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            CGlobals::totnkpts = CGlobals::nkpath + 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_24028: {
            let mut intvl: ::core::ffi::c_double =
                dis / (CGlobals::unfold_nkpts - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            'port_c_scope_24030: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::nkpath {
                    'port_c_scope_24060: {
                        *CGlobals::np.offset(i as isize) = (sqrt(
                            pow(
                                (*(*(*CGlobals::kpath.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    * CGlobals::rtv_c[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                    + (*(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        * CGlobals::rtv_c[2 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                    + (*(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize))
                                        * CGlobals::rtv_c[3 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize],
                                2 as ::core::ffi::c_int as ::core::ffi::c_double,
                            ) + pow(
                                (*(*(*CGlobals::kpath.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    * CGlobals::rtv_c[1 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                    + (*(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        * CGlobals::rtv_c[2 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize]
                                    + (*(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize))
                                        * CGlobals::rtv_c[3 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize],
                                2 as ::core::ffi::c_int as ::core::ffi::c_double,
                            ) + pow(
                                (*(*(*CGlobals::kpath.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    - *(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                    * CGlobals::rtv_c[1 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                    + (*(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                        * CGlobals::rtv_c[2 as ::core::ffi::c_int as usize]
                                            [3 as ::core::ffi::c_int as usize]
                                    + (*(*(*CGlobals::kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize))
                                        * CGlobals::rtv_c[3 as ::core::ffi::c_int as usize]
                                            [3 as ::core::ffi::c_int as usize],
                                2 as ::core::ffi::c_int as ::core::ffi::c_double,
                            ),
                        ) / intvl)
                            as ::core::ffi::c_int;
                        if *CGlobals::np.offset(i as isize) == 0 as ::core::ffi::c_int {
                            *CGlobals::np.offset(i as isize) = 1 as ::core::ffi::c_int;
                        }
                        *CGlobals::np.offset(i as isize) =
                            *CGlobals::np.offset(i as isize) + 1 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::totnkpts = 0 as ::core::ffi::c_int;
            'port_c_scope_24032: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::nkpath {
                    CGlobals::totnkpts += *CGlobals::np.offset(i as isize);
                    i += 1;
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn rtv_c_by_rtv(mut S: *mut *mut ::core::ffi::c_double) {
    let mut detABC: ::core::ffi::c_double = CGlobals::rtv[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        - CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        - CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        - CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut inv: *mut *mut ::core::ffi::c_double = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_22023: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            let fresh11 = &raw mut *inv.offset(i as isize);
            *fresh11 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut ::core::ffi::c_double;
            i += 1;
        }
    }
    *(*inv.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                    [3 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(1 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                    [2 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(1 as ::core::ffi::c_int as isize)).offset(3 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                    [3 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(2 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                    [1 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(2 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                    [3 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(2 as ::core::ffi::c_int as isize)).offset(3 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                    [1 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(3 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                    [2 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(3 as ::core::ffi::c_int as isize)).offset(2 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                    [1 as ::core::ffi::c_int as usize])
            / detABC;
    *(*inv.offset(3 as ::core::ffi::c_int as isize)).offset(3 as ::core::ffi::c_int as isize) =
        (CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            - CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                    [2 as ::core::ffi::c_int as usize])
            / detABC;
    'port_c_scope_22033: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_22144: {
                j = 1 as ::core::ffi::c_int;
                while j <= 3 as ::core::ffi::c_int {
                    *(*S.offset(i as isize)).offset(j as isize) = 0.0f64;
                    j += 1;
                }
            }
            i += 1;
        }
    }
    'port_c_scope_22034: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_22077: {
                j = 1 as ::core::ffi::c_int;
                while j <= 3 as ::core::ffi::c_int {
                    'port_c_scope_22081: {
                        k = 1 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            *(*S.offset(i as isize)).offset(j as isize) += CGlobals::rtv_c
                                [i as usize][k as usize]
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
    'port_c_scope_22035: {
        i = 0 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            free(*inv.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(inv as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn set_KGrids() {
    let mut i: ::core::ffi::c_int = 0;
    let mut kloop: ::core::ffi::c_int = 0;
    let mut kloopi: ::core::ffi::c_int = 0;
    let mut kloopj: ::core::ffi::c_int = 0;
    let mut frac_rtv_c: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut kdis: ::core::ffi::c_double = 0.;
    let mut dis2pk: ::core::ffi::c_double = 0.;
    let mut vec_K: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut vec_K2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    vec_K = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    vec_K2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    frac_rtv_c = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_20539: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            let fresh9 = &raw mut *frac_rtv_c.offset(i as isize);
            *fresh9 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut ::core::ffi::c_double;
            i += 1;
        }
    }
    rtv_c_by_rtv(frac_rtv_c);
    CGlobals::T_kGrids1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::totnkpts as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_kGrids2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::totnkpts as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_kGrids3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::totnkpts as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_KGrids1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::totnkpts as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_KGrids2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::totnkpts as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_KGrids3 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::totnkpts as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_kdis = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::totnkpts as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut ::core::ffi::c_double;
    CGlobals::T_kpath_kdis = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::nkpath as size_t)
            .wrapping_add(1 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_20549: {
        kloopi = 0 as ::core::ffi::c_int;
        while kloopi <= CGlobals::nkpath {
            'port_c_scope_21875: {
                let fresh10 = &raw mut *CGlobals::T_kpath_kdis.offset(kloopi as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(2 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            kloopi += 1;
        }
    }
    kloop = 1 as ::core::ffi::c_int;
    'port_c_scope_20551: {
        kloopi = 1 as ::core::ffi::c_int;
        while kloopi <= CGlobals::nkpath {
            'port_c_scope_21647: {
                'port_c_scope_21648: {
                    kloopj = 1 as ::core::ffi::c_int;
                    while kloopj <= *CGlobals::np.offset(kloopi as isize) {
                        'port_c_scope_21652: {
                            *CGlobals::T_kGrids1.offset(kloop as isize) = *(*(*CGlobals::kpath
                                .offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                                + (kloopj - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    * (*(*(*CGlobals::kpath.offset(kloopi as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(kloopi as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    / (*CGlobals::np.offset(kloopi as isize)
                                        - 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_double;
                            *CGlobals::T_kGrids2.offset(kloop as isize) = *(*(*CGlobals::kpath
                                .offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                                + (kloopj - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    * (*(*(*CGlobals::kpath.offset(kloopi as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(kloopi as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    / (*CGlobals::np.offset(kloopi as isize)
                                        - 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_double;
                            *CGlobals::T_kGrids3.offset(kloop as isize) = *(*(*CGlobals::kpath
                                .offset(kloopi as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                                + (kloopj - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    * (*(*(*CGlobals::kpath.offset(kloopi as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*(*CGlobals::kpath.offset(kloopi as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize))
                                    / (*CGlobals::np.offset(kloopi as isize)
                                        - 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_double;
                            kloop += 1;
                        }
                        kloopj += 1;
                    }
                }
            }
            kloopi += 1;
        }
    }
    'port_c_scope_20552: {
        kloop = 1 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_21473: {
                *CGlobals::T_KGrids1.offset(kloop as isize) = *CGlobals::T_kGrids1
                    .offset(kloop as isize)
                    * *(*frac_rtv_c.offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                    + *CGlobals::T_kGrids2.offset(kloop as isize)
                        * *(*frac_rtv_c.offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                    + *CGlobals::T_kGrids3.offset(kloop as isize)
                        * *(*frac_rtv_c.offset(3 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                *CGlobals::T_KGrids2.offset(kloop as isize) = *CGlobals::T_kGrids1
                    .offset(kloop as isize)
                    * *(*frac_rtv_c.offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                    + *CGlobals::T_kGrids2.offset(kloop as isize)
                        * *(*frac_rtv_c.offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                    + *CGlobals::T_kGrids3.offset(kloop as isize)
                        * *(*frac_rtv_c.offset(3 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                *CGlobals::T_KGrids3.offset(kloop as isize) = *CGlobals::T_kGrids1
                    .offset(kloop as isize)
                    * *(*frac_rtv_c.offset(1 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                    + *CGlobals::T_kGrids2.offset(kloop as isize)
                        * *(*frac_rtv_c.offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                    + *CGlobals::T_kGrids3.offset(kloop as isize)
                        * *(*frac_rtv_c.offset(3 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
            }
            kloop += 1;
        }
    }
    kdis = 0.0f64;
    kloop = 1 as ::core::ffi::c_int;
    'port_c_scope_20555: {
        kloopi = 1 as ::core::ffi::c_int;
        while kloopi <= CGlobals::nkpath {
            'port_c_scope_21081: {
                *(*CGlobals::T_kpath_kdis.offset(kloopi as isize))
                    .offset(1 as ::core::ffi::c_int as isize) = kdis;
                *vec_K.offset(0 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *vec_K.offset(1 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *vec_K.offset(2 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                kloop += *CGlobals::np.offset(kloopi as isize) - 1 as ::core::ffi::c_int;
                *vec_K2.offset(0 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *vec_K2.offset(1 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *vec_K2.offset(2 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                dis2pk = distwovec(vec_K, vec_K2);
                kdis += dis2pk;
                *(*CGlobals::T_kpath_kdis.offset(kloopi as isize))
                    .offset(2 as ::core::ffi::c_int as isize) = kdis;
                kloop += 1;
            }
            kloopi += 1;
        }
    }
    kdis = 0.0f64;
    *CGlobals::T_kdis.offset(1 as ::core::ffi::c_int as isize) = kdis;
    'port_c_scope_20558: {
        kloop = 2 as ::core::ffi::c_int;
        while kloop <= CGlobals::totnkpts {
            'port_c_scope_20609: {
                *vec_K.offset(0 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset((kloop - 1 as ::core::ffi::c_int) as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset((kloop - 1 as ::core::ffi::c_int) as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset((kloop - 1 as ::core::ffi::c_int) as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *vec_K.offset(1 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset((kloop - 1 as ::core::ffi::c_int) as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset((kloop - 1 as ::core::ffi::c_int) as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset((kloop - 1 as ::core::ffi::c_int) as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *vec_K.offset(2 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset((kloop - 1 as ::core::ffi::c_int) as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset((kloop - 1 as ::core::ffi::c_int) as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset((kloop - 1 as ::core::ffi::c_int) as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                *vec_K2.offset(0 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize];
                *vec_K2.offset(1 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize];
                *vec_K2.offset(2 as ::core::ffi::c_int as isize) = *CGlobals::T_KGrids1
                    .offset(kloop as isize)
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids2.offset(kloop as isize)
                        * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *CGlobals::T_KGrids3.offset(kloop as isize)
                        * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize];
                dis2pk = distwovec(vec_K, vec_K2);
                kdis += dis2pk;
                *CGlobals::T_kdis.offset(kloop as isize) = kdis;
            }
            kloop += 1;
        }
    }
    'port_c_scope_20559: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            free(*frac_rtv_c.offset(i as isize) as *mut ::core::ffi::c_void);
            i += 1;
        }
    }
    free(frac_rtv_c as *mut ::core::ffi::c_void);
    free(vec_K as *mut ::core::ffi::c_void);
    free(vec_K2 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn free_KGrids() {
    let mut kloopi: ::core::ffi::c_int = 0;
    free(CGlobals::T_kGrids1 as *mut ::core::ffi::c_void);
    free(CGlobals::T_kGrids2 as *mut ::core::ffi::c_void);
    free(CGlobals::T_kGrids3 as *mut ::core::ffi::c_void);
    free(CGlobals::T_KGrids1 as *mut ::core::ffi::c_void);
    free(CGlobals::T_KGrids2 as *mut ::core::ffi::c_void);
    free(CGlobals::T_KGrids3 as *mut ::core::ffi::c_void);
    free(CGlobals::T_kdis as *mut ::core::ffi::c_void);
    'port_c_scope_13300: {
        kloopi = 0 as ::core::ffi::c_int;
        while kloopi <= CGlobals::nkpath {
            'port_c_scope_13312: {
                free(*CGlobals::T_kpath_kdis.offset(kloopi as isize) as *mut ::core::ffi::c_void);
            }
            kloopi += 1;
        }
    }
    free(CGlobals::T_kpath_kdis as *mut ::core::ffi::c_void);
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
        'port_c_scope_13668: {
            fclose(fp1);
            remove(&raw mut operate1 as *mut ::core::ffi::c_char);
        }
    }
    'port_c_scope_13495: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_13538: {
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
                    'port_c_scope_13554: {
                        'port_c_scope_13555: {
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
    'port_c_scope_13496: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_13500: {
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
unsafe extern "C" fn generate_gnuplot_example(mut SpinP_switch: ::core::ffi::c_int) {
    let mut file_EV: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_EV0: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut kloopi: ::core::ffi::c_int = 0;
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
        'port_c_scope_19342: {
            printf(
                b"Failure of saving the System.Name.unfold_plotexample file.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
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
    fprintf(
        fp_EV0,
        b"'%s' %f,\0" as *const u8 as *const ::core::ffi::c_char,
        *(*CGlobals::kname.offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize),
        *(*CGlobals::T_kpath_kdis.offset(1 as ::core::ffi::c_int as isize))
            .offset(1 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_18995: {
        kloopi = 1 as ::core::ffi::c_int;
        while kloopi < CGlobals::nkpath {
            'port_c_scope_19182: {
                if strcmp(
                    *(*CGlobals::kname.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                        .offset(1 as ::core::ffi::c_int as isize),
                    *(*CGlobals::kname.offset(kloopi as isize))
                        .offset(2 as ::core::ffi::c_int as isize),
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_19185: {
                        fprintf(
                            fp_EV0,
                            b"'%s' %f,\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*CGlobals::kname.offset(kloopi as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *(*CGlobals::T_kpath_kdis.offset(kloopi as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                } else {
                    'port_c_scope_19186: {
                        fprintf(
                            fp_EV0,
                            b"'%s/%s' %f,\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*CGlobals::kname.offset((kloopi + 1 as ::core::ffi::c_int) as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*CGlobals::kname.offset(kloopi as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *(*CGlobals::T_kpath_kdis.offset(kloopi as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        );
                    }
                }
            }
            kloopi += 1;
        }
    }
    fprintf(
        fp_EV0,
        b"'%s' %f)\n\0" as *const u8 as *const ::core::ffi::c_char,
        *(*CGlobals::kname.offset(CGlobals::nkpath as isize))
            .offset(2 as ::core::ffi::c_int as isize),
        *(*CGlobals::T_kpath_kdis.offset(CGlobals::nkpath as isize))
            .offset(2 as ::core::ffi::c_int as isize),
    );
    fprintf(
        fp_EV0,
        b"set xrange [0:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
        *(*CGlobals::T_kpath_kdis.offset(CGlobals::nkpath as isize))
            .offset(2 as ::core::ffi::c_int as isize),
    );
    fprintf(
        fp_EV0,
        b"set arrow nohead from 0,0 to %f,0\n\0" as *const u8 as *const ::core::ffi::c_char,
        *(*CGlobals::T_kpath_kdis.offset(CGlobals::nkpath as isize))
            .offset(2 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_18999: {
        kloopi = 1 as ::core::ffi::c_int;
        while kloopi < CGlobals::nkpath {
            'port_c_scope_19066: {
                fprintf(
                    fp_EV0,
                    b"set arrow nohead from \0" as *const u8 as *const ::core::ffi::c_char,
                );
                fprintf(
                    fp_EV0,
                    b"%f,%f to %f,%f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *(*CGlobals::T_kpath_kdis.offset(kloopi as isize))
                        .offset(2 as ::core::ffi::c_int as isize),
                    CGlobals::unfold_lbound * eV2Hartree,
                    *(*CGlobals::T_kpath_kdis.offset(kloopi as isize))
                        .offset(2 as ::core::ffi::c_int as isize),
                    CGlobals::unfold_ubound * eV2Hartree,
                );
            }
            kloopi += 1;
        }
    }
    fprintf(
        fp_EV0,
        b"set style circle radius 0\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if SpinP_switch == 0 as ::core::ffi::c_int || SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_19018: {
            fprintf(
                fp_EV0,
                b"plot '%s.unfold_totup' using 1:2:($3)*0.05 notitle with circles lc rgb 'red'\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
        }
    } else if SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_19021: {
            fprintf(
                fp_EV0,
                b"plot '%s.unfold_tot' using 1:2:($3)*0.05 notitle with circles lc rgb 'red'\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
        }
    }
    if fp_EV0 != NULL.cast() {
        fclose(fp_EV0);
    }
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
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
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
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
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
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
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
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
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
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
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
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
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
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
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
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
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
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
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
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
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
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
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
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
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
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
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
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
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
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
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
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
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
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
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
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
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
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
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
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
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
    pub(super) static mut Norb: ::core::ffi::c_int = 0;
    pub(super) static mut natom: ::core::ffi::c_int = 0;
    pub(super) static mut Norbperatom: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut tabr4RN: *mut *mut *mut ::core::ffi::c_int =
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
    pub(super) static mut tv_c: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub(super) static mut rtv_c: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub(super) static mut TCpyCell_c: ::core::ffi::c_int = 0;
    pub(super) static mut CpyCell_c: ::core::ffi::c_int = 0;
    pub(super) static mut atv_c: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut atv_c_ijk: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut ratv_c: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub(super) static mut Cell_Volume_c: ::core::ffi::c_double = 0.;
    pub(super) static mut nkpath: ::core::ffi::c_int = 0;
    pub(super) static mut kpath: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub(super) static mut kname: *mut *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_char>() as *mut *mut *mut ::core::ffi::c_char;
    pub(super) static mut T_KGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut T_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut T_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut T_kGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut T_kGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut T_kGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut T_kdis: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut T_kpath_kdis: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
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
