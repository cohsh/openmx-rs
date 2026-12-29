// Original source: source/Circular_Search.c, compiled without -DSIGMAEK.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn kgrid_dist(
        x1: ::core::ffi::c_double,
        x2: ::core::ffi::c_double,
        y1: ::core::ffi::c_double,
        y2: ::core::ffi::c_double,
        z1: ::core::ffi::c_double,
        z2: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Print_kxyzEig(
        Pdata_s: *mut ::core::ffi::c_char,
        kx: ::core::ffi::c_double,
        ky: ::core::ffi::c_double,
        kz: ::core::ffi::c_double,
        l: ::core::ffi::c_int,
        EIG: ::core::ffi::c_double,
    );
    fn name_Nband(
        fname1: *mut ::core::ffi::c_char,
        fname2: *mut ::core::ffi::c_char,
        l: ::core::ffi::c_int,
    );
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
    fn func_Newton(
        k1: *mut ::core::ffi::c_double,
        E1: ::core::ffi::c_double,
        k2: *mut ::core::ffi::c_double,
        E2: ::core::ffi::c_double,
        k3: *mut ::core::ffi::c_double,
        E3: *mut ::core::ffi::c_double,
        EF: ::core::ffi::c_double,
        l: ::core::ffi::c_int,
        loopMAX: ::core::ffi::c_int,
    );
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_double(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_double,
        defval: ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_doublev(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_double,
        defval: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn EigenValue_Problem(
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
        calc_switch: ::core::ffi::c_int,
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
pub type kSpin = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const Shift_K_Point: ::core::ffi::c_double = 0.0f64;

#[no_mangle]
pub unsafe extern "C" fn kgrid_dotprod(
    mut x1: ::core::ffi::c_double,
    mut x2: ::core::ffi::c_double,
    mut y1: ::core::ffi::c_double,
    mut y2: ::core::ffi::c_double,
    mut z1: ::core::ffi::c_double,
    mut z2: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut kg1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut kg2: [::core::ffi::c_double; 3] = [0.; 3];
    kg1[0 as ::core::ffi::c_int as usize] = CGlobals::rtv[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize]
        * x1
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] * y1
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] * z1;
    kg1[1 as ::core::ffi::c_int as usize] = CGlobals::rtv[1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize]
        * x1
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] * y1
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] * z1;
    kg1[2 as ::core::ffi::c_int as usize] = CGlobals::rtv[1 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize]
        * x1
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] * y1
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] * z1;
    kg2[0 as ::core::ffi::c_int as usize] = CGlobals::rtv[1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize]
        * x2
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] * y2
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] * z2;
    kg2[1 as ::core::ffi::c_int as usize] = CGlobals::rtv[1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize]
        * x2
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] * y2
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] * z2;
    kg2[2 as ::core::ffi::c_int as usize] = CGlobals::rtv[1 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize]
        * x2
        + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] * y2
        + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] * z2;
    return kg1[0 as ::core::ffi::c_int as usize] * kg2[0 as ::core::ffi::c_int as usize]
        + kg1[1 as ::core::ffi::c_int as usize] * kg2[1 as ::core::ffi::c_int as usize]
        + kg1[2 as ::core::ffi::c_int as usize] * kg2[2 as ::core::ffi::c_int as usize];
}
#[no_mangle]
pub unsafe extern "C" fn Circular_Search() -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i_debug: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut j2: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut S_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut E_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut size_Tknum: ::core::ffi::c_int = 0;
    let mut S2_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut E2_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T2_knum: ::core::ffi::c_int = 0;
    let mut trial_Newton: ::core::ffi::c_int = 5 as ::core::ffi::c_int;
    let mut namelen: ::core::ffi::c_int = 0;
    let mut num_procs: ::core::ffi::c_int = 0;
    let mut myrank: ::core::ffi::c_int = 0;
    let mut fname_FS: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_MP: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_Spin: [::core::ffi::c_char; 256] = [0; 256];
    let mut Pdata_s: [::core::ffi::c_char; 256] = [0; 256];
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Time_EIG: ::core::ffi::c_double = 0.;
    let mut Time_Contour: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Time_MulP: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut k_xyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EIGEN_MP: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut E1: ::core::ffi::c_double = 0.;
    let mut E2: ::core::ffi::c_double = 0.;
    let mut EF: ::core::ffi::c_double = 0.;
    let mut phiMesh: ::core::ffi::c_int = 0;
    let mut LoopMax: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
    let mut Count_Cc: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut hit_Total: ::core::ffi::c_int = 0;
    let mut phi: ::core::ffi::c_double = 0.;
    let mut phi_Cc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Ccheck: [::core::ffi::c_double; 2] = [0.; 2];
    let mut phi1_Cc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut phi2_Cc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut k_xyz_Cc: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut EIG_Cc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EIG_l: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut StartGrid_1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut StartGrid_2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut SearchLength: ::core::ffi::c_double = 0.;
    let mut data1: [::core::ffi::c_double; 5] = [0.; 5];
    let mut data2: [::core::ffi::c_double; 5] = [0.; 5];
    let mut data3: [::core::ffi::c_double; 5] = [0.; 5];
    let mut SeaLen_Cs: ::core::ffi::c_double = 0.;
    let mut MulP_Cc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut OrbMulP_Cc: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_Cc: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut Nup: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ndw: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ntheta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Nphi: [::core::ffi::c_double; 2] = [0.; 2];
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut num_procs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myrank);
    input_open(&raw mut CGlobals::fname as *mut ::core::ffi::c_char);
    r_vec[0 as ::core::ffi::c_int as usize] = -0.5f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 0.1f64;
    input_doublev(
        b"Energy.Range\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut CGlobals::E_Range as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    if CGlobals::E_Range[0 as ::core::ffi::c_int as usize]
        > CGlobals::E_Range[1 as ::core::ffi::c_int as usize]
    {
        'port_c_scope_17741: {
            d0 = CGlobals::E_Range[0 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[0 as ::core::ffi::c_int as usize] =
                CGlobals::E_Range[1 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[1 as ::core::ffi::c_int as usize] = d0;
        }
    }
    input_int(
        b"Eigen.Newton\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::switch_Eigen_Newton,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::switch_Eigen_Newton != 0 as ::core::ffi::c_int {
        CGlobals::switch_Eigen_Newton = 1 as ::core::ffi::c_int;
    }
    input_int(
        b"Calc.Type.3mesh\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::plane_3mesh,
        1 as ::core::ffi::c_int,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = 0.3f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 0.3f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 0.0f64;
    input_doublev(
        b"Start.kGrid1\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut StartGrid_1 as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = 0.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 0.0f64;
    input_doublev(
        b"Start.kGrid2\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut StartGrid_2 as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    input_double(
        b"Search.kLength\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut SearchLength,
        0.1f64,
    );
    input_int(
        b"Search.phi.Mesh\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut phiMesh,
        7 as ::core::ffi::c_int,
    );
    input_int(
        b"Trial.Newton\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut trial_Newton,
        5 as ::core::ffi::c_int,
    );
    if trial_Newton < 2 as ::core::ffi::c_int {
        trial_Newton = 2 as ::core::ffi::c_int;
    }
    r_vec[0 as ::core::ffi::c_int as usize] = 1.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 1.0f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 1.0f64;
    input_doublev(
        b"MulP.Vec.Scale\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::MulP_VecScale as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    input_close();
    k = 1 as ::core::ffi::c_int;
    'port_c_scope_9106: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_17567: {
                k += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    n = k - 1 as ::core::ffi::c_int;
    n2 = 2 as ::core::ffi::c_int * k + 2 as ::core::ffi::c_int;
    S_knum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num_procs as size_t),
    ) as *mut ::core::ffi::c_int;
    E_knum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num_procs as size_t),
    ) as *mut ::core::ffi::c_int;
    S2_knum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num_procs as size_t),
    ) as *mut ::core::ffi::c_int;
    E2_knum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num_procs as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::EIGEN = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_9114: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            *CGlobals::EIGEN.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        printf(
            b"########### SEARCH START ##################\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    if myrank == 0 as ::core::ffi::c_int {
        printf(
            b"########### Division Calc Bands ###########\n\0" as *const u8
                as *const ::core::ffi::c_char,
        );
    }
    size_Tknum = phiMesh + 1 as ::core::ffi::c_int;
    k_xyz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_9119: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_17412: {
                let fresh0 = &raw mut *k_xyz.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((size_Tknum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    EIGEN_MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(((size_Tknum + 1 as ::core::ffi::c_int) * n2) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_9121: {
        i = 0 as ::core::ffi::c_int;
        while i < (size_Tknum + 1 as ::core::ffi::c_int) * n2 {
            *EIGEN_MP.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    EIG_l = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((size_Tknum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_9123: {
        i = 0 as ::core::ffi::c_int;
        while i <= phiMesh {
            if phiMesh < 2 as ::core::ffi::c_int {
                break;
            }
            'port_c_scope_17203: {
                *(*k_xyz.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) = StartGrid_1
                    [0 as ::core::ffi::c_int as usize]
                    + (StartGrid_2[0 as ::core::ffi::c_int as usize]
                        - StartGrid_1[0 as ::core::ffi::c_int as usize])
                        * (2.0f64 * i as ::core::ffi::c_double)
                        / (2.0f64 * phiMesh as ::core::ffi::c_double)
                    + Shift_K_Point;
                *(*k_xyz.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) = StartGrid_1
                    [1 as ::core::ffi::c_int as usize]
                    + (StartGrid_2[1 as ::core::ffi::c_int as usize]
                        - StartGrid_1[1 as ::core::ffi::c_int as usize])
                        * (2.0f64 * i as ::core::ffi::c_double)
                        / (2.0f64 * phiMesh as ::core::ffi::c_double)
                    - Shift_K_Point;
                *(*k_xyz.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) = StartGrid_1
                    [2 as ::core::ffi::c_int as usize]
                    + (StartGrid_2[2 as ::core::ffi::c_int as usize]
                        - StartGrid_1[2 as ::core::ffi::c_int as usize])
                        * (2.0f64 * i as ::core::ffi::c_double)
                        / (2.0f64 * phiMesh as ::core::ffi::c_double)
                    + 2 as ::core::ffi::c_int as ::core::ffi::c_double * Shift_K_Point;
            }
            i += 1;
        }
    }
    T_knum = size_Tknum;
    'port_c_scope_9125: {
        i = 0 as ::core::ffi::c_int;
        while i < num_procs {
            'port_c_scope_17043: {
                if T_knum <= i {
                    'port_c_scope_17046: {
                        *S_knum.offset(i as isize) = -(10 as ::core::ffi::c_int);
                        *E_knum.offset(i as isize) = -(100 as ::core::ffi::c_int);
                    }
                } else if T_knum < num_procs {
                    'port_c_scope_17049: {
                        *S_knum.offset(i as isize) = i;
                        *E_knum.offset(i as isize) = i;
                    }
                } else {
                    'port_c_scope_17050: {
                        d0 = T_knum as ::core::ffi::c_double / num_procs as ::core::ffi::c_double;
                        *S_knum.offset(i as isize) =
                            (i as ::core::ffi::c_double * (d0 + 0.0001f64)) as ::core::ffi::c_int;
                        *E_knum.offset(i as isize) = ((i + 1 as ::core::ffi::c_int)
                            as ::core::ffi::c_double
                            * (d0 + 0.0001f64))
                            as ::core::ffi::c_int
                            - 1 as ::core::ffi::c_int;
                        if i == num_procs - 1 as ::core::ffi::c_int {
                            *E_knum.offset(i as isize) = T_knum - 1 as ::core::ffi::c_int;
                        }
                        if *E_knum.offset(i as isize) < 0 as ::core::ffi::c_int {
                            *E_knum.offset(i as isize) = 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_9126: {
        i = *S_knum.offset(myrank as isize);
        while i <= *E_knum.offset(myrank as isize) {
            'port_c_scope_16956: {
                EigenValue_Problem(
                    *(*k_xyz.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize),
                    *(*k_xyz.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize),
                    *(*k_xyz.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize),
                    0 as ::core::ffi::c_int,
                );
                'port_c_scope_16958: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= 2 as ::core::ffi::c_int * n {
                        'port_c_scope_16962: {
                            *EIGEN_MP.offset((i * n2 + l) as isize) =
                                *CGlobals::EIGEN.offset(l as isize);
                        }
                        l += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_9127: {
        i = 0 as ::core::ffi::c_int;
        while i < num_procs {
            'port_c_scope_16868: {
                k = *S_knum.offset(i as isize) * n2;
                l = abs(*E_knum.offset(i as isize) - *S_knum.offset(i as isize)
                    + 1 as ::core::ffi::c_int)
                    * n2;
                MPI_Barrier(MPI_COMM_WORLD);
                MPI_Bcast(
                    EIGEN_MP.offset(k as isize) as *mut ::core::ffi::c_double
                        as *mut ::core::ffi::c_void,
                    l,
                    MPI_DOUBLE,
                    i,
                    MPI_COMM_WORLD,
                );
            }
            i += 1;
        }
    }
    CGlobals::l_min = 0 as ::core::ffi::c_int;
    CGlobals::l_max = 0 as ::core::ffi::c_int;
    CGlobals::l_cal = 0 as ::core::ffi::c_int;
    EF = (CGlobals::E_Range[1 as ::core::ffi::c_int as usize]
        + CGlobals::E_Range[0 as ::core::ffi::c_int as usize])
        / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
    'port_c_scope_9132: {
        l = 1 as ::core::ffi::c_int;
        while l <= 2 as ::core::ffi::c_int * n {
            'port_c_scope_16679: {
                E1 = *EIGEN_MP.offset((0 as ::core::ffi::c_int + l) as isize);
                E2 = *EIGEN_MP.offset((0 as ::core::ffi::c_int + l) as isize);
                'port_c_scope_16682: {
                    i = 0 as ::core::ffi::c_int;
                    while i < size_Tknum {
                        'port_c_scope_16736: {
                            if E1 > *EIGEN_MP.offset((i * n2 + l) as isize) {
                                E1 = *EIGEN_MP.offset((i * n2 + l) as isize);
                            }
                            if E2 < *EIGEN_MP.offset((i * n2 + l) as isize) {
                                E2 = *EIGEN_MP.offset((i * n2 + l) as isize);
                            }
                        }
                        i += 1;
                    }
                }
                if (E1 - EF) * (E2 - EF) <= 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                    'port_c_scope_16685: {
                        if CGlobals::l_cal == 0 as ::core::ffi::c_int {
                            'port_c_scope_16688: {
                                CGlobals::l_cal = 1 as ::core::ffi::c_int;
                                CGlobals::l_min = l;
                                CGlobals::l_max = l;
                            }
                        } else if CGlobals::l_cal > 0 as ::core::ffi::c_int {
                            'port_c_scope_16691: {
                                CGlobals::l_max = l;
                            }
                        }
                    }
                }
            }
            l += 1;
        }
    }
    if CGlobals::l_cal > 0 as ::core::ffi::c_int {
        'port_c_scope_16625: {
            CGlobals::l_cal = CGlobals::l_max - CGlobals::l_min + 1 as ::core::ffi::c_int;
            if myrank == 0 as ::core::ffi::c_int {
                printf(
                    b"The number of BANDs %4d (%4d->%4d)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    CGlobals::l_cal,
                    CGlobals::l_min,
                    CGlobals::l_max,
                );
            }
        }
    } else {
        'port_c_scope_16626: {
            if myrank == 0 as ::core::ffi::c_int {
                printf(
                    b"No Bands in this Energy level(%lf).\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    EF,
                );
            }
            return -(1 as ::core::ffi::c_int);
        }
    }
    Count_Cc = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::l_cal + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_9135: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::l_cal {
            *Count_Cc.offset(i as isize) = 0 as ::core::ffi::c_int;
            i += 1;
        }
    }
    k_xyz_Cc = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::l_cal + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_9137: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::l_cal {
            'port_c_scope_16518: {
                let fresh1 = &raw mut *k_xyz_Cc.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_16520: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_16524: {
                            let fresh2 =
                                &raw mut *(*k_xyz_Cc.offset(i as isize)).offset(j as isize);
                            *fresh2 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((LoopMax + 2 as ::core::ffi::c_int) as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    phi_Cc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((LoopMax + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    phi1_Cc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((LoopMax + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    phi2_Cc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((LoopMax + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_9141: {
        i = 0 as ::core::ffi::c_int;
        while i < LoopMax + 2 as ::core::ffi::c_int {
            *phi_Cc.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    EIG_Cc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::l_cal + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_9143: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::l_cal {
            'port_c_scope_16410: {
                let fresh3 = &raw mut *EIG_Cc.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((LoopMax + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    CGlobals::Data_MulP = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_9145: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < 4 as ::core::ffi::c_int {
            'port_c_scope_16262: {
                let fresh4 = &raw mut *CGlobals::Data_MulP.offset(i1 as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::l_cal + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_16264: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= CGlobals::l_cal {
                        'port_c_scope_16268: {
                            let fresh5 = &raw mut *(*CGlobals::Data_MulP.offset(i1 as isize))
                                .offset(l as isize);
                            *fresh5 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_16270: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= CGlobals::atomnum {
                                    'port_c_scope_16274: {
                                        let fresh6 = &raw mut *(*(*CGlobals::Data_MulP
                                            .offset(i1 as isize))
                                        .offset(l as isize))
                                        .offset(j as isize);
                                        *fresh6 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (CGlobals::TNO_MAX + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_16276: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= CGlobals::TNO_MAX {
                                                *(*(*(*CGlobals::Data_MulP.offset(i1 as isize))
                                                    .offset(l as isize))
                                                .offset(j as isize))
                                                .offset(k as isize) = 0.0f64;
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
            }
            i1 += 1;
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_16201: {
            strcpy(
                &raw mut fname_FS as *mut ::core::ffi::c_char,
                &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_FS as *mut ::core::ffi::c_char,
                b".FS\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp2 = fopen(
                &raw mut fname_FS as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if i_debug == 1 as ::core::ffi::c_int {
                'port_c_scope_16207: {
                    strcat(
                        &raw mut fname_FS as *mut ::core::ffi::c_char,
                        b"1\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fp1 = fopen(
                        &raw mut fname_FS as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                }
            }
        }
    }
    'port_c_scope_9147: {
        l = CGlobals::l_min;
        while l <= CGlobals::l_max {
            'port_c_scope_12645: {
                i = 0 as ::core::ffi::c_int;
                while i <= phiMesh {
                    if phiMesh < 2 as ::core::ffi::c_int {
                        break;
                    }
                    'port_c_scope_16042: {
                        *(*k_xyz.offset(0 as ::core::ffi::c_int as isize)).offset(i as isize) =
                            StartGrid_1[0 as ::core::ffi::c_int as usize]
                                + (StartGrid_2[0 as ::core::ffi::c_int as usize]
                                    - StartGrid_1[0 as ::core::ffi::c_int as usize])
                                    * (2.0f64 * i as ::core::ffi::c_double)
                                    / (2.0f64 * phiMesh as ::core::ffi::c_double)
                                + Shift_K_Point;
                        *(*k_xyz.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize) =
                            StartGrid_1[1 as ::core::ffi::c_int as usize]
                                + (StartGrid_2[1 as ::core::ffi::c_int as usize]
                                    - StartGrid_1[1 as ::core::ffi::c_int as usize])
                                    * (2.0f64 * i as ::core::ffi::c_double)
                                    / (2.0f64 * phiMesh as ::core::ffi::c_double)
                                - Shift_K_Point;
                        *(*k_xyz.offset(2 as ::core::ffi::c_int as isize)).offset(i as isize) =
                            StartGrid_1[2 as ::core::ffi::c_int as usize]
                                + (StartGrid_2[2 as ::core::ffi::c_int as usize]
                                    - StartGrid_1[2 as ::core::ffi::c_int as usize])
                                    * (2.0f64 * i as ::core::ffi::c_double)
                                    / (2.0f64 * phiMesh as ::core::ffi::c_double)
                                + 2 as ::core::ffi::c_int as ::core::ffi::c_double * Shift_K_Point;
                    }
                    i += 1;
                }
            }
            j2 = 0 as ::core::ffi::c_int;
            'port_c_scope_12647: {
                i = 0 as ::core::ffi::c_int;
                while i < phiMesh {
                    'port_c_scope_15837: {
                        if (*EIGEN_MP.offset((i * n2 + l) as isize) - EF)
                            * (*EIGEN_MP.offset(((i + 1 as ::core::ffi::c_int) * n2 + l) as isize)
                                - EF)
                            <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                        {
                            'port_c_scope_15840: {
                                'port_c_scope_15841: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 3 as ::core::ffi::c_int {
                                        'port_c_scope_15941: {
                                            data1[k as usize] =
                                                *(*k_xyz.offset(k as isize)).offset(i as isize);
                                            data2[k as usize] = *(*k_xyz.offset(k as isize))
                                                .offset((i + 1 as ::core::ffi::c_int) as isize);
                                        }
                                        k += 1;
                                    }
                                }
                                func_Newton(
                                    &raw mut data1 as *mut ::core::ffi::c_double,
                                    *EIGEN_MP.offset((i * n2 + l) as isize),
                                    &raw mut data2 as *mut ::core::ffi::c_double,
                                    *EIGEN_MP
                                        .offset(((i + 1 as ::core::ffi::c_int) * n2 + l) as isize),
                                    &raw mut data3 as *mut ::core::ffi::c_double,
                                    &raw mut E1,
                                    EF,
                                    l,
                                    trial_Newton,
                                );
                                'port_c_scope_15843: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 3 as ::core::ffi::c_int {
                                        'port_c_scope_15862: {
                                            *(*(*k_xyz_Cc
                                                .offset((l - CGlobals::l_min) as isize))
                                            .offset(k as isize))
                                            .offset(0 as ::core::ffi::c_int as isize) =
                                                data3[k as usize];
                                        }
                                        k += 1;
                                    }
                                }
                                *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) = E1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            MPI_Barrier(MPI_COMM_WORLD);
            Ccheck[0 as ::core::ffi::c_int as usize] = 0.00f64;
            Ccheck[1 as ::core::ffi::c_int as usize] = 0.00f64;
            'port_c_scope_12651: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 < 100 as ::core::ffi::c_int {
                    'port_c_scope_14112: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= phiMesh {
                            'port_c_scope_15276: {
                                phi = (i as ::core::ffi::c_double
                                    / phiMesh as ::core::ffi::c_double
                                    - 0.5f64)
                                    * PI;
                                if i1 > 0 as ::core::ffi::c_int {
                                    phi += *phi_Cc.offset((i1 - 1 as ::core::ffi::c_int) as isize);
                                }
                                if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
                                    'port_c_scope_15674: {
                                        k1 = SearchLength * cos(phi);
                                        k2 = SearchLength * sin(phi);
                                        k3 = 0.0f64;
                                    }
                                } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
                                    'port_c_scope_15677: {
                                        k1 = 0.0f64;
                                        k2 = SearchLength * cos(phi);
                                        k3 = SearchLength * sin(phi);
                                    }
                                } else if CGlobals::plane_3mesh == 3 as ::core::ffi::c_int {
                                    'port_c_scope_15680: {
                                        k1 = SearchLength * sin(phi);
                                        k2 = 0.0f64;
                                        k3 = SearchLength * cos(phi);
                                    }
                                }
                                k1 += CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                    + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize)
                                    + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize);
                                k2 += CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                                    * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                    + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                        * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize)
                                    + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                        * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize);
                                k3 += CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                                    * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                    + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                        * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize)
                                    + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                        * *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize);
                                *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize) = (CGlobals::tv
                                    [1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    * k1
                                    + CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                        * k2
                                    + CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                        * k3)
                                    / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                    / PI;
                                *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i as isize) = (CGlobals::tv
                                    [2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    * k1
                                    + CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                        * k2
                                    + CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                        * k3)
                                    / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                    / PI;
                                *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(i as isize) = (CGlobals::tv
                                    [3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize]
                                    * k1
                                    + CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                        * k2
                                    + CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                        * k3)
                                    / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                    / PI;
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_14113: {
                        i = *S_knum.offset(myrank as isize);
                        while i <= *E_knum.offset(myrank as isize) {
                            'port_c_scope_15210: {
                                EigenValue_Problem(
                                    *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize),
                                    *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i as isize),
                                    *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i as isize),
                                    0 as ::core::ffi::c_int,
                                );
                                *EIG_l.offset(i as isize) = *CGlobals::EIGEN.offset(l as isize);
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_14114: {
                        i = 0 as ::core::ffi::c_int;
                        while i < num_procs {
                            'port_c_scope_15117: {
                                k = *S_knum.offset(i as isize);
                                l1 = abs(*E_knum.offset(i as isize) - *S_knum.offset(i as isize)
                                    + 1 as ::core::ffi::c_int);
                                MPI_Barrier(MPI_COMM_WORLD);
                                MPI_Bcast(
                                    EIG_l.offset(k as isize) as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    l1,
                                    MPI_DOUBLE,
                                    i,
                                    MPI_COMM_WORLD,
                                );
                                MPI_Barrier(MPI_COMM_WORLD);
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_14115: {
                        i = 0 as ::core::ffi::c_int;
                        while i < phiMesh {
                            if (*EIG_l.offset(i as isize) - EF)
                                * (*EIG_l.offset((i + 1 as ::core::ffi::c_int) as isize) - EF)
                                <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                            {
                                'port_c_scope_14323: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 3 as ::core::ffi::c_int {
                                        'port_c_scope_15037: {
                                            data1[k as usize] =
                                                *(*k_xyz.offset(k as isize)).offset(i as isize);
                                            data2[k as usize] = *(*k_xyz.offset(k as isize))
                                                .offset((i + 1 as ::core::ffi::c_int) as isize);
                                        }
                                        k += 1;
                                    }
                                }
                                func_Newton(
                                    &raw mut data1 as *mut ::core::ffi::c_double,
                                    *EIG_l.offset(i as isize),
                                    &raw mut data2 as *mut ::core::ffi::c_double,
                                    *EIG_l.offset((i + 1 as ::core::ffi::c_int) as isize),
                                    &raw mut data3 as *mut ::core::ffi::c_double,
                                    &raw mut E1,
                                    EF,
                                    l,
                                    trial_Newton,
                                );
                                'port_c_scope_14325: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 3 as ::core::ffi::c_int {
                                        'port_c_scope_14969: {
                                            *(*(*k_xyz_Cc
                                                .offset((l - CGlobals::l_min) as isize))
                                            .offset(k as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize) =
                                                data3[k as usize];
                                        }
                                        k += 1;
                                    }
                                }
                                *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize) = E1;
                                *phi_Cc.offset(i1 as isize) = (i as ::core::ffi::c_double
                                    / phiMesh as ::core::ffi::c_double
                                    - 0.5f64)
                                    * PI;
                                d0 = kgrid_dotprod(
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        - StartGrid_1[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                        - StartGrid_1[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        - StartGrid_1[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                        - StartGrid_1[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        - StartGrid_1[2 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                        - StartGrid_1[2 as ::core::ffi::c_int as usize],
                                );
                                d0 /= kgrid_dist(
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                    StartGrid_1[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                    StartGrid_1[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                    StartGrid_1[2 as ::core::ffi::c_int as usize],
                                );
                                d0 /= kgrid_dist(
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    StartGrid_1[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    StartGrid_1[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    StartGrid_1[2 as ::core::ffi::c_int as usize],
                                );
                                d1 = kgrid_dotprod(
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        - StartGrid_2[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                        - StartGrid_2[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        - StartGrid_2[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                        - StartGrid_2[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize)
                                        - StartGrid_2[2 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize)
                                        - StartGrid_2[2 as ::core::ffi::c_int as usize],
                                );
                                d1 /= kgrid_dist(
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                    StartGrid_2[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                    StartGrid_2[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                    StartGrid_2[2 as ::core::ffi::c_int as usize],
                                );
                                d1 /= kgrid_dist(
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    StartGrid_2[0 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    StartGrid_2[1 as ::core::ffi::c_int as usize],
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    StartGrid_2[2 as ::core::ffi::c_int as usize],
                                );
                                *phi1_Cc.offset(i1 as isize) = acos(d0);
                                *phi2_Cc.offset(i1 as isize) = acos(d1);
                                break;
                            } else {
                                MPI_Barrier(MPI_COMM_WORLD);
                                i += 1;
                            }
                        }
                    }
                    if i1 > 0 as ::core::ffi::c_int {
                        *phi_Cc.offset(i1 as isize) +=
                            *phi_Cc.offset((i1 - 1 as ::core::ffi::c_int) as isize);
                    }
                    Ccheck[0 as ::core::ffi::c_int as usize] += acos(d0);
                    Ccheck[1 as ::core::ffi::c_int as usize] += acos(d1);
                    if myrank == 0 as ::core::ffi::c_int {
                        printf(
                            b"%lf    %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            Ccheck[0 as ::core::ffi::c_int as usize],
                            Ccheck[1 as ::core::ffi::c_int as usize],
                        );
                    }
                    if Ccheck[0 as ::core::ffi::c_int as usize]
                        >= 2 as ::core::ffi::c_int as ::core::ffi::c_double * PI
                        || Ccheck[1 as ::core::ffi::c_int as usize]
                            >= 2 as ::core::ffi::c_int as ::core::ffi::c_double * PI
                    {
                        'port_c_scope_14147: {
                            'port_c_scope_14148: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 3 as ::core::ffi::c_int {
                                    'port_c_scope_14180: {
                                        *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(k as isize))
                                        .offset((i1 + 1 as ::core::ffi::c_int) as isize) =
                                            *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                                .offset(k as isize))
                                            .offset(0 as ::core::ffi::c_int as isize);
                                    }
                                    k += 1;
                                }
                            }
                            *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                .offset((i1 + 1 as ::core::ffi::c_int) as isize) = *(*EIG_Cc
                                .offset((l - CGlobals::l_min) as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        }
                    }
                    if Ccheck[0 as ::core::ffi::c_int as usize]
                        >= 2 as ::core::ffi::c_int as ::core::ffi::c_double * PI
                        || Ccheck[1 as ::core::ffi::c_int as usize]
                            >= 2 as ::core::ffi::c_int as ::core::ffi::c_double * PI
                    {
                        break;
                    }
                    i1 += 1;
                }
            }
            *Count_Cc.offset((l - CGlobals::l_min) as isize) = i1 + 1 as ::core::ffi::c_int;
            if i_debug == 1 as ::core::ffi::c_int && myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_13987: {
                    'port_c_scope_13988: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                            'port_c_scope_13992: {
                                Print_kxyzEig(
                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(i1 as isize),
                                    l,
                                    *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                        .offset(i1 as isize),
                                );
                                fprintf(
                                    fp1,
                                    b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                );
                            }
                            i1 += 1;
                        }
                    }
                }
            }
            if i_debug == 1 as ::core::ffi::c_int && myrank == 0 as ::core::ffi::c_int {
                fprintf(fp1, b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            if !(*Count_Cc.offset((l - CGlobals::l_min) as isize) <= 0 as ::core::ffi::c_int) {
                d0 = 0.0f64;
                'port_c_scope_12657: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                        'port_c_scope_13829: {
                            d0 += kgrid_dist(
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(i1 as isize),
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(i1 as isize),
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset((i1 + 1 as ::core::ffi::c_int) as isize),
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(i1 as isize),
                            );
                        }
                        i1 += 1;
                    }
                }
                if myrank == 0 as ::core::ffi::c_int {
                    printf(
                        b"Next Search Length: %10.6lf (%10.6lf)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        d0 / *Count_Cc.offset((l - CGlobals::l_min) as isize)
                            as ::core::ffi::c_double,
                        SearchLength,
                    );
                }
                SeaLen_Cs =
                    d0 / *Count_Cc.offset((l - CGlobals::l_min) as isize) as ::core::ffi::c_double;
                'port_c_scope_12660: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1
                        < *Count_Cc.offset((l - CGlobals::l_min) as isize) - 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_12846: {
                            'port_c_scope_12847: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= phiMesh {
                                    'port_c_scope_13230: {
                                        phi = (i as ::core::ffi::c_double
                                            / phiMesh as ::core::ffi::c_double
                                            - 0.5f64)
                                            * PI;
                                        if i1 > 0 as ::core::ffi::c_int {
                                            phi += *phi_Cc
                                                .offset((i1 - 1 as ::core::ffi::c_int) as isize);
                                        }
                                        if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
                                            'port_c_scope_13631: {
                                                k1 = SeaLen_Cs * cos(phi);
                                                k2 = SeaLen_Cs * sin(phi);
                                                k3 = 0.0f64;
                                            }
                                        } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
                                            'port_c_scope_13634: {
                                                k1 = 0.0f64;
                                                k2 = SeaLen_Cs * cos(phi);
                                                k3 = SeaLen_Cs * sin(phi);
                                            }
                                        } else if CGlobals::plane_3mesh == 3 as ::core::ffi::c_int {
                                            'port_c_scope_13637: {
                                                k1 = SeaLen_Cs * sin(phi);
                                                k2 = 0.0f64;
                                                k3 = SeaLen_Cs * cos(phi);
                                            }
                                        }
                                        k1 += CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            * *(*(*k_xyz_Cc
                                                .offset((l - CGlobals::l_min) as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize)
                                            + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                * *(*(*k_xyz_Cc
                                                    .offset((l - CGlobals::l_min) as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(i1 as isize)
                                            + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize]
                                                * *(*(*k_xyz_Cc
                                                    .offset((l - CGlobals::l_min) as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(i1 as isize);
                                        k2 += CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize]
                                            * *(*(*k_xyz_Cc
                                                .offset((l - CGlobals::l_min) as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize)
                                            + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                                * *(*(*k_xyz_Cc
                                                    .offset((l - CGlobals::l_min) as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(i1 as isize)
                                            + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                                * *(*(*k_xyz_Cc
                                                    .offset((l - CGlobals::l_min) as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(i1 as isize);
                                        k3 += CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                            [3 as ::core::ffi::c_int as usize]
                                            * *(*(*k_xyz_Cc
                                                .offset((l - CGlobals::l_min) as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i1 as isize)
                                            + CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                                * *(*(*k_xyz_Cc
                                                    .offset((l - CGlobals::l_min) as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(i1 as isize)
                                            + CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                                * *(*(*k_xyz_Cc
                                                    .offset((l - CGlobals::l_min) as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(i1 as isize);
                                        *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(i as isize) = (CGlobals::tv
                                            [1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            * k1
                                            + CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                                * k2
                                            + CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                                * k3)
                                            / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                            / PI;
                                        *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(i as isize) = (CGlobals::tv
                                            [2 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            * k1
                                            + CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                                * k2
                                            + CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                                * k3)
                                            / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                            / PI;
                                        *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(i as isize) = (CGlobals::tv
                                            [3 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            * k1
                                            + CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize]
                                                * k2
                                            + CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize]
                                                * k3)
                                            / 2 as ::core::ffi::c_int as ::core::ffi::c_double
                                            / PI;
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_12848: {
                                i = *S_knum.offset(myrank as isize);
                                while i <= *E_knum.offset(myrank as isize) {
                                    'port_c_scope_13164: {
                                        EigenValue_Problem(
                                            *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(i as isize),
                                            *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(i as isize),
                                            *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(i as isize),
                                            0 as ::core::ffi::c_int,
                                        );
                                        *EIG_l.offset(i as isize) =
                                            *CGlobals::EIGEN.offset(l as isize);
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_12849: {
                                i = 0 as ::core::ffi::c_int;
                                while i < num_procs {
                                    'port_c_scope_13081: {
                                        k = *S_knum.offset(i as isize);
                                        l1 = abs(*E_knum.offset(i as isize)
                                            - *S_knum.offset(i as isize)
                                            + 1 as ::core::ffi::c_int);
                                        MPI_Barrier(MPI_COMM_WORLD);
                                        MPI_Bcast(
                                            EIG_l.offset(k as isize) as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            l1,
                                            MPI_DOUBLE,
                                            i,
                                            MPI_COMM_WORLD,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            'port_c_scope_12850: {
                                i = 0 as ::core::ffi::c_int;
                                while i < phiMesh {
                                    if (*EIG_l.offset(i as isize) - EF)
                                        * (*EIG_l.offset((i + 1 as ::core::ffi::c_int) as isize)
                                            - EF)
                                        <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                    {
                                        'port_c_scope_12878: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 3 as ::core::ffi::c_int {
                                                'port_c_scope_13001: {
                                                    data1[k as usize] = *(*k_xyz
                                                        .offset(k as isize))
                                                    .offset(i as isize);
                                                    data2[k as usize] = *(*k_xyz
                                                        .offset(k as isize))
                                                    .offset((i + 1 as ::core::ffi::c_int) as isize);
                                                }
                                                k += 1;
                                            }
                                        }
                                        func_Newton(
                                            &raw mut data1 as *mut ::core::ffi::c_double,
                                            *EIG_l.offset(i as isize),
                                            &raw mut data2 as *mut ::core::ffi::c_double,
                                            *EIG_l.offset((i + 1 as ::core::ffi::c_int) as isize),
                                            &raw mut data3 as *mut ::core::ffi::c_double,
                                            &raw mut E1,
                                            EF,
                                            l,
                                            trial_Newton,
                                        );
                                        'port_c_scope_12880: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 3 as ::core::ffi::c_int {
                                                'port_c_scope_12925: {
                                                    *(*(*k_xyz_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(k as isize))
                                                    .offset(
                                                        (i1 + 1 as ::core::ffi::c_int) as isize,
                                                    ) = data3[k as usize];
                                                }
                                                k += 1;
                                            }
                                        }
                                        *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset((i1 + 1 as ::core::ffi::c_int) as isize) = E1;
                                        *phi_Cc.offset(i1 as isize) = (i as ::core::ffi::c_double
                                            / phiMesh as ::core::ffi::c_double
                                            - 0.5f64)
                                            * PI;
                                        break;
                                    } else {
                                        i += 1;
                                    }
                                }
                            }
                            if i1 > 0 as ::core::ffi::c_int {
                                *phi_Cc.offset(i1 as isize) +=
                                    *phi_Cc.offset((i1 - 1 as ::core::ffi::c_int) as isize);
                            }
                        }
                        i1 += 1;
                    }
                }
                if myrank == 0 as ::core::ffi::c_int {
                    'port_c_scope_12663: {
                        'port_c_scope_12664: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 <= *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                                'port_c_scope_12744: {
                                    Print_kxyzEig(
                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                        *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize),
                                        *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize),
                                        *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i1 as isize),
                                        l,
                                        *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(i1 as isize),
                                    );
                                    fprintf(
                                        fp2,
                                        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                    );
                                }
                                i1 += 1;
                            }
                        }
                        Print_kxyzEig(
                            &raw mut Pdata_s as *mut ::core::ffi::c_char,
                            *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(0 as ::core::ffi::c_int as isize),
                            l,
                            *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                        );
                        fprintf(
                            fp2,
                            b"%s\n\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut Pdata_s as *mut ::core::ffi::c_char,
                        );
                    }
                }
            }
            l += 1;
        }
    }
    hit_Total = 0.0f64 as ::core::ffi::c_int;
    'port_c_scope_9149: {
        l = CGlobals::l_min;
        while l <= CGlobals::l_max {
            hit_Total += *Count_Cc.offset((l - CGlobals::l_min) as isize);
            l += 1;
        }
    }
    if i_debug == 1 as ::core::ffi::c_int && myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_12596: {
            fclose(fp1);
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_12584: {
            fclose(fp2);
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_12393: {
            strcpy(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                b".AtomMulP\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp1,
                b"                                      \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fclose(fp1);
            'port_c_scope_12399: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                    'port_c_scope_12475: {
                        strcpy(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut *(&raw mut CGlobals::OrbSym as *mut [::core::ffi::c_char; 2])
                                .offset(i1 as isize)
                                as *mut ::core::ffi::c_char,
                        );
                        fp1 = fopen(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fprintf(
                            fp1,
                            b"                                    \n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fclose(fp1);
                    }
                    i1 += 1;
                }
            }
            'port_c_scope_12400: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_12404: {
                        strcpy(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            *CGlobals::OrbName.offset(i1 as isize),
                        );
                        fp1 = fopen(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fprintf(
                            fp1,
                            b"                                    \n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        fclose(fp1);
                    }
                    i1 += 1;
                }
            }
        }
    }
    MPI_Barrier(MPI_COMM_WORLD);
    MulP_Cc = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(4 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_9155: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_12304: {
                let fresh7 = &raw mut *MulP_Cc.offset(i as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                        ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                            * (LoopMax + 2 as ::core::ffi::c_int))
                            as size_t,
                    ),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_12306: {
                    k = 0 as ::core::ffi::c_int;
                    while k
                        < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                            * (LoopMax + 2 as ::core::ffi::c_int)
                    {
                        *(*MulP_Cc.offset(i as isize)).offset(k as isize) = 0.0f64;
                        k += 1;
                    }
                }
            }
            i += 1;
        }
    }
    OrbMulP_Cc = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_9157: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_12177: {
                let fresh8 = &raw mut *OrbMulP_Cc.offset(i as isize);
                *fresh8 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_12179: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                        'port_c_scope_12183: {
                            let fresh9 =
                                &raw mut *(*OrbMulP_Cc.offset(i as isize)).offset(j as isize);
                            *fresh9 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                            * (LoopMax + 2 as ::core::ffi::c_int))
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_12185: {
                                k = 0 as ::core::ffi::c_int;
                                while k
                                    < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                        * (LoopMax + 2 as ::core::ffi::c_int)
                                {
                                    *(*(*OrbMulP_Cc.offset(i as isize)).offset(j as isize))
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
    Orb2MulP_Cc = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(4 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_9159: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_12047: {
                let fresh10 = &raw mut *Orb2MulP_Cc.offset(i as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                        (CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                            + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_12049: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_12053: {
                            let fresh11 =
                                &raw mut *(*Orb2MulP_Cc.offset(i as isize)).offset(j as isize);
                            *fresh11 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                            * (LoopMax + 2 as ::core::ffi::c_int))
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_12055: {
                                k = 0 as ::core::ffi::c_int;
                                while k
                                    < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                        * (LoopMax + 2 as ::core::ffi::c_int)
                                {
                                    *(*(*Orb2MulP_Cc.offset(i as isize)).offset(j as isize))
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
    'port_c_scope_9160: {
        l = CGlobals::l_min;
        while l <= CGlobals::l_max {
            if !(*Count_Cc.offset((l - CGlobals::l_min) as isize) < 1 as ::core::ffi::c_int) {
                T2_knum = *Count_Cc.offset((l - CGlobals::l_min) as isize);
                'port_c_scope_9853: {
                    i = 0 as ::core::ffi::c_int;
                    while i < num_procs {
                        'port_c_scope_11862: {
                            if T2_knum <= i {
                                'port_c_scope_11865: {
                                    *S2_knum.offset(i as isize) = -(10 as ::core::ffi::c_int);
                                    *E2_knum.offset(i as isize) = -(100 as ::core::ffi::c_int);
                                }
                            } else if T2_knum < num_procs {
                                'port_c_scope_11868: {
                                    *S2_knum.offset(i as isize) = i;
                                    *E2_knum.offset(i as isize) = i;
                                }
                            } else {
                                'port_c_scope_11869: {
                                    d0 = T2_knum as ::core::ffi::c_double
                                        / num_procs as ::core::ffi::c_double;
                                    *S2_knum.offset(i as isize) = (i as ::core::ffi::c_double
                                        * (d0 + 0.0001f64))
                                        as ::core::ffi::c_int;
                                    *E2_knum.offset(i as isize) = ((i + 1 as ::core::ffi::c_int)
                                        as ::core::ffi::c_double
                                        * (d0 + 0.0001f64))
                                        as ::core::ffi::c_int
                                        - 1 as ::core::ffi::c_int;
                                    if i == num_procs - 1 as ::core::ffi::c_int {
                                        *E2_knum.offset(i as isize) =
                                            T2_knum - 1 as ::core::ffi::c_int;
                                    }
                                    if *E2_knum.offset(i as isize) < 0 as ::core::ffi::c_int {
                                        *E2_knum.offset(i as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_9854: {
                    j = *S2_knum.offset(myrank as isize);
                    while j <= *E2_knum.offset(myrank as isize) {
                        'port_c_scope_11720: {
                            'port_c_scope_11721: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::atomnum {
                                    'port_c_scope_11725: {
                                        'port_c_scope_11726: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1
                                                <= CGlobals::ClaOrb_MAX
                                                    [0 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_11784: {
                                                    'port_c_scope_11785: {
                                                        j1 = 0 as ::core::ffi::c_int;
                                                        while j1 < 4 as ::core::ffi::c_int {
                                                            'port_c_scope_11789: {
                                                                *(*(*OrbMulP_Cc
                                                                    .offset(j1 as isize))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ) = 0 as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                            }
                                                            j1 += 1;
                                                        }
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                        'port_c_scope_11727: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1
                                                <= CGlobals::ClaOrb_MAX
                                                    [1 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_11731: {
                                                    'port_c_scope_11732: {
                                                        j1 = 0 as ::core::ffi::c_int;
                                                        while j1 < 4 as ::core::ffi::c_int {
                                                            'port_c_scope_11736: {
                                                                *(*(*Orb2MulP_Cc
                                                                    .offset(j1 as isize))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ) = 0 as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                            }
                                                            j1 += 1;
                                                        }
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                MPI_Barrier(MPI_COMM_WORLD);
                'port_c_scope_9856: {
                    j = *S2_knum.offset(myrank as isize);
                    while j <= *E2_knum.offset(myrank as isize) {
                        'port_c_scope_11470: {
                            EigenValue_Problem(
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                .offset(j as isize),
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize))
                                .offset(j as isize),
                                *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                    .offset(2 as ::core::ffi::c_int as isize))
                                .offset(j as isize),
                                1 as ::core::ffi::c_int,
                            );
                            'port_c_scope_11472: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::atomnum {
                                    'port_c_scope_11476: {
                                        'port_c_scope_11477: {
                                            j1 = 0 as ::core::ffi::c_int;
                                            while j1 < 4 as ::core::ffi::c_int {
                                                'port_c_scope_11481: {
                                                    *(*MulP_Cc.offset(j1 as isize)).offset(
                                                        (j * (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            + i)
                                                            as isize,
                                                    ) = 0.0f64;
                                                    'port_c_scope_11483: {
                                                        i1 = 0 as ::core::ffi::c_int;
                                                        while i1
                                                            < *CGlobals::Total_NumOrbs.offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            )
                                                        {
                                                            'port_c_scope_11487: {
                                                                *(*(*Orb2MulP_Cc
                                                                    .offset(j1 as isize))
                                                                .offset(
                                                                    *(*CGlobals::ClaOrb.offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i1 as isize)
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ) += *(*(*(*CGlobals::Data_MulP
                                                                    .offset(j1 as isize))
                                                                .offset(
                                                                    (l - CGlobals::l_min) as isize,
                                                                ))
                                                                .offset(
                                                                    (i + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize);
                                                                *(*MulP_Cc.offset(j1 as isize))
                                                                    .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ) += *(*(*(*CGlobals::Data_MulP
                                                                    .offset(j1 as isize))
                                                                .offset(
                                                                    (l - CGlobals::l_min) as isize,
                                                                ))
                                                                .offset(
                                                                    (i + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize);
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                                j1 += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                MPI_Barrier(MPI_COMM_WORLD);
                'port_c_scope_9858: {
                    i = 0 as ::core::ffi::c_int;
                    while i < num_procs {
                        'port_c_scope_11285: {
                            k = *S2_knum.offset(i as isize)
                                * (CGlobals::atomnum + 1 as ::core::ffi::c_int);
                            i2 = abs(*E2_knum.offset(i as isize) - *S2_knum.offset(i as isize)
                                + 1 as ::core::ffi::c_int)
                                * (CGlobals::atomnum + 1 as ::core::ffi::c_int);
                            MPI_Barrier(MPI_COMM_WORLD);
                            'port_c_scope_11289: {
                                j1 = 0 as ::core::ffi::c_int;
                                while j1 < 4 as ::core::ffi::c_int {
                                    'port_c_scope_11293: {
                                        MPI_Bcast(
                                            (*MulP_Cc.offset(j1 as isize)).offset(k as isize)
                                                as *mut ::core::ffi::c_double
                                                as *mut ::core::ffi::c_void,
                                            i2,
                                            MPI_DOUBLE,
                                            i,
                                            MPI_COMM_WORLD,
                                        );
                                        'port_c_scope_11295: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1
                                                <= CGlobals::ClaOrb_MAX
                                                    [1 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_11299: {
                                                    MPI_Bcast(
                                                        (*(*Orb2MulP_Cc.offset(j1 as isize))
                                                            .offset(i1 as isize))
                                                        .offset(k as isize)
                                                            as *mut ::core::ffi::c_double
                                                            as *mut ::core::ffi::c_void,
                                                        i2,
                                                        MPI_DOUBLE,
                                                        i,
                                                        MPI_COMM_WORLD,
                                                    );
                                                }
                                                i1 += 1;
                                            }
                                        }
                                    }
                                    j1 += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_9859: {
                    j = 0 as ::core::ffi::c_int;
                    while j < *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                        'port_c_scope_11137: {
                            'port_c_scope_11138: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::atomnum {
                                    'port_c_scope_11142: {
                                        'port_c_scope_11143: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1
                                                <= CGlobals::ClaOrb_MAX
                                                    [0 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_11147: {
                                                    'port_c_scope_11148: {
                                                        i2 = 0 as ::core::ffi::c_int;
                                                        while i2
                                                            <= CGlobals::ClaOrb_MAX
                                                                [1 as ::core::ffi::c_int as usize]
                                                        {
                                                            'port_c_scope_11152: {
                                                                if CGlobals::OrbSym[i1 as usize][0
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    as ::core::ffi::c_int
                                                                    == *(*CGlobals::OrbName
                                                                        .offset(i2 as isize))
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    )
                                                                        as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_11155: {
                                                                        'port_c_scope_11156: {
                                                                            j1 = 0 as ::core::ffi::c_int;
                                                                            while j1 < 4 as ::core::ffi::c_int {
                                                                                'port_c_scope_11160: {
                                                                                    *(*(*OrbMulP_Cc.offset(j1 as isize)).offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                        )
                                                                                        += *(*(*Orb2MulP_Cc.offset(j1 as isize))
                                                                                            .offset(i2 as isize))
                                                                                            .offset(
                                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                            );
                                                                                }
                                                                                j1 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            i2 += 1;
                                                        }
                                                    }
                                                }
                                                i1 += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
                if myrank == 0 as ::core::ffi::c_int {
                    'port_c_scope_10311: {
                        strcpy(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b".AtomMulP\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        fp1 = fopen(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        'port_c_scope_10315: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                                'port_c_scope_10902: {
                                    Print_kxyzEig(
                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                        *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize),
                                        *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize),
                                        *(*(*k_xyz_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize),
                                        l,
                                        *(*EIG_Cc.offset((l - CGlobals::l_min) as isize))
                                            .offset(j as isize),
                                    );
                                    fprintf(
                                        fp1,
                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                    );
                                    'port_c_scope_10905: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::atomnum {
                                            'port_c_scope_10917: {
                                                fprintf(
                                                    fp1,
                                                    b"%10.6lf %10.6lf \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*MulP_Cc
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(
                                                        (j * (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            + i)
                                                            as isize,
                                                    ),
                                                    *(*MulP_Cc
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(
                                                        (j * (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            + i)
                                                            as isize,
                                                    ),
                                                );
                                                fprintf(
                                                    fp1,
                                                    b"%10.6lf %10.6lf \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*MulP_Cc
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(
                                                        (j * (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            + i)
                                                            as isize,
                                                    ),
                                                    *(*MulP_Cc
                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                    .offset(
                                                        (j * (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            + i)
                                                            as isize,
                                                    ),
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    fprintf(
                                        fp1,
                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                                j += 1;
                            }
                        }
                        fclose(fp1);
                        'port_c_scope_10317: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                'port_c_scope_10611: {
                                    strcpy(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                    );
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        &raw mut *(&raw mut CGlobals::OrbSym
                                            as *mut [::core::ffi::c_char; 2])
                                            .offset(i1 as isize)
                                            as *mut ::core::ffi::c_char,
                                    );
                                    fp1 = fopen(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    'port_c_scope_10616: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                                            'port_c_scope_10626: {
                                                Print_kxyzEig(
                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                    *(*(*k_xyz_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    *(*(*k_xyz_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    *(*(*k_xyz_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    l,
                                                    *(*EIG_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(j as isize),
                                                );
                                                fprintf(
                                                    fp1,
                                                    b"%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                );
                                                'port_c_scope_10629: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::atomnum {
                                                        'port_c_scope_10641: {
                                                            fprintf(
                                                                fp1,
                                                                b"%10.6lf %10.6lf \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*OrbMulP_Cc.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                                *(*(*OrbMulP_Cc.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                            );
                                                            fprintf(
                                                                fp1,
                                                                b"%10.6lf %10.6lf \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*OrbMulP_Cc.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                                *(*(*OrbMulP_Cc.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp1,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    fclose(fp1);
                                }
                                i1 += 1;
                            }
                        }
                        'port_c_scope_10318: {
                            i1 = 1 as ::core::ffi::c_int;
                            while i1 <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                'port_c_scope_10322: {
                                    strcpy(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                    );
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        *CGlobals::OrbName.offset(i1 as isize),
                                    );
                                    fp1 = fopen(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    'port_c_scope_10327: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                                            'port_c_scope_10337: {
                                                Print_kxyzEig(
                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                    *(*(*k_xyz_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    *(*(*k_xyz_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    *(*(*k_xyz_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    l,
                                                    *(*EIG_Cc
                                                        .offset((l - CGlobals::l_min) as isize))
                                                    .offset(j as isize),
                                                );
                                                fprintf(
                                                    fp1,
                                                    b"%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                );
                                                'port_c_scope_10340: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::atomnum {
                                                        'port_c_scope_10352: {
                                                            fprintf(
                                                                fp1,
                                                                b"%10.6lf %10.6lf \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*Orb2MulP_Cc.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                                *(*(*Orb2MulP_Cc.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                            );
                                                            fprintf(
                                                                fp1,
                                                                b"%10.6lf %10.6lf \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*(*Orb2MulP_Cc.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                                *(*(*Orb2MulP_Cc.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i1 as isize))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                fprintf(
                                                    fp1,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    fclose(fp1);
                                }
                                i1 += 1;
                            }
                        }
                    }
                }
                if myrank == 0 as ::core::ffi::c_int {
                    'port_c_scope_9863: {
                        strcpy(
                            &raw mut fname_Spin as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        name_Nband(
                            &raw mut fname_Spin as *mut ::core::ffi::c_char,
                            b".Pxyz_\0" as *const u8 as *const ::core::ffi::c_char
                                as *mut ::core::ffi::c_char,
                            l,
                        );
                        fp1 = fopen(
                            &raw mut fname_Spin as *mut ::core::ffi::c_char,
                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        'port_c_scope_9867: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *Count_Cc.offset((l - CGlobals::l_min) as isize) {
                                'port_c_scope_9877: {
                                    'port_c_scope_9878: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 3 as ::core::ffi::c_int {
                                            'port_c_scope_10159: {
                                                fprintf(
                                                    fp1,
                                                    b"%10.6lf \0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                                                        [(i + 1 as ::core::ffi::c_int) as usize]
                                                        * *(*(*k_xyz_Cc.offset(
                                                            (l - CGlobals::l_min) as isize,
                                                        ))
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                        .offset(j as isize)
                                                        + CGlobals::rtv
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [(i + 1 as ::core::ffi::c_int)
                                                                as usize]
                                                            * *(*(*k_xyz_Cc.offset(
                                                                (l - CGlobals::l_min) as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize)
                                                        + CGlobals::rtv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [(i + 1 as ::core::ffi::c_int)
                                                                as usize]
                                                            * *(*(*k_xyz_Cc.offset(
                                                                (l - CGlobals::l_min) as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    Re11 = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    Re22 = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    Re12 = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    Im12 = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                    'port_c_scope_9883: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::atomnum {
                                            'port_c_scope_10047: {
                                                Re11 += *(*MulP_Cc
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (j * (CGlobals::atomnum
                                                        + 1 as ::core::ffi::c_int)
                                                        + i)
                                                        as isize,
                                                );
                                                Re22 += *(*MulP_Cc
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (j * (CGlobals::atomnum
                                                        + 1 as ::core::ffi::c_int)
                                                        + i)
                                                        as isize,
                                                );
                                                Re12 += *(*MulP_Cc
                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (j * (CGlobals::atomnum
                                                        + 1 as ::core::ffi::c_int)
                                                        + i)
                                                        as isize,
                                                );
                                                Im12 += *(*MulP_Cc
                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                .offset(
                                                    (j * (CGlobals::atomnum
                                                        + 1 as ::core::ffi::c_int)
                                                        + i)
                                                        as isize,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    EulerAngle_Spin(
                                        1 as ::core::ffi::c_int,
                                        Re11,
                                        Re22,
                                        Re12,
                                        Im12,
                                        Re12,
                                        -Im12,
                                        &raw mut Nup as *mut ::core::ffi::c_double,
                                        &raw mut Ndw as *mut ::core::ffi::c_double,
                                        &raw mut Ntheta as *mut ::core::ffi::c_double,
                                        &raw mut Nphi as *mut ::core::ffi::c_double,
                                    );
                                    fprintf(
                                        fp1,
                                        b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                        CGlobals::MulP_VecScale[0 as ::core::ffi::c_int as usize]
                                            * (Nup[0 as ::core::ffi::c_int as usize]
                                                - Ndw[0 as ::core::ffi::c_int as usize])
                                            * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                            * cos(Nphi[0 as ::core::ffi::c_int as usize]),
                                    );
                                    fprintf(
                                        fp1,
                                        b"%10.6lf  \0" as *const u8 as *const ::core::ffi::c_char,
                                        CGlobals::MulP_VecScale[1 as ::core::ffi::c_int as usize]
                                            * (Nup[0 as ::core::ffi::c_int as usize]
                                                - Ndw[0 as ::core::ffi::c_int as usize])
                                            * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                            * sin(Nphi[0 as ::core::ffi::c_int as usize]),
                                    );
                                    fprintf(
                                        fp1,
                                        b"%10.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        CGlobals::MulP_VecScale[2 as ::core::ffi::c_int as usize]
                                            * (Nup[0 as ::core::ffi::c_int as usize]
                                                - Ndw[0 as ::core::ffi::c_int as usize])
                                            * cos(Ntheta[0 as ::core::ffi::c_int as usize]),
                                    );
                                }
                                j += 1;
                            }
                        }
                        fclose(fp1);
                    }
                }
            }
            l += 1;
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_9608: {
            strcpy(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                b".AtomMulP\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                b"r+\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
            fprintf(
                fp1,
                b"%6d %4d\0" as *const u8 as *const ::core::ffi::c_char,
                hit_Total,
                CGlobals::atomnum,
            );
            fclose(fp1);
            'port_c_scope_9615: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                    'port_c_scope_9714: {
                        strcpy(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut *(&raw mut CGlobals::OrbSym as *mut [::core::ffi::c_char; 2])
                                .offset(i1 as isize)
                                as *mut ::core::ffi::c_char,
                        );
                        fp1 = fopen(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                        fprintf(
                            fp1,
                            b"%6d %4d\0" as *const u8 as *const ::core::ffi::c_char,
                            hit_Total,
                            CGlobals::atomnum,
                        );
                        fclose(fp1);
                    }
                    i1 += 1;
                }
            }
            'port_c_scope_9616: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_9620: {
                        strcpy(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            *CGlobals::OrbName.offset(i1 as isize),
                        );
                        fp1 = fopen(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                        fprintf(
                            fp1,
                            b"%6d %4d\0" as *const u8 as *const ::core::ffi::c_char,
                            hit_Total,
                            CGlobals::atomnum,
                        );
                        fclose(fp1);
                    }
                    i1 += 1;
                }
            }
        }
    }
    'port_c_scope_9162: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_9588: {
                free(*MulP_Cc.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(MulP_Cc as *mut ::core::ffi::c_void);
    'port_c_scope_9164: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_9528: {
                'port_c_scope_9529: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                        'port_c_scope_9544: {
                            free(*(*OrbMulP_Cc.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*OrbMulP_Cc.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(OrbMulP_Cc as *mut ::core::ffi::c_void);
    'port_c_scope_9166: {
        i = 0 as ::core::ffi::c_int;
        while i < 4 as ::core::ffi::c_int {
            'port_c_scope_9468: {
                'port_c_scope_9469: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_9484: {
                            free(*(*Orb2MulP_Cc.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*Orb2MulP_Cc.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Orb2MulP_Cc as *mut ::core::ffi::c_void);
    free(Count_Cc as *mut ::core::ffi::c_void);
    'port_c_scope_9169: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::l_cal {
            'port_c_scope_9404: {
                'port_c_scope_9405: {
                    j = 0 as ::core::ffi::c_int;
                    while j < 3 as ::core::ffi::c_int {
                        'port_c_scope_9420: {
                            free(*(*k_xyz_Cc.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*k_xyz_Cc.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(k_xyz_Cc as *mut ::core::ffi::c_void);
    free(phi_Cc as *mut ::core::ffi::c_void);
    free(phi1_Cc as *mut ::core::ffi::c_void);
    free(phi2_Cc as *mut ::core::ffi::c_void);
    'port_c_scope_9174: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::l_cal {
            'port_c_scope_9353: {
                free(*EIG_Cc.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(EIG_Cc as *mut ::core::ffi::c_void);
    free(S_knum as *mut ::core::ffi::c_void);
    free(E_knum as *mut ::core::ffi::c_void);
    'port_c_scope_9178: {
        i = 0 as ::core::ffi::c_int;
        while i < 3 as ::core::ffi::c_int {
            'port_c_scope_9309: {
                free(*k_xyz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(k_xyz as *mut ::core::ffi::c_void);
    free(EIGEN_MP as *mut ::core::ffi::c_void);
    free(CGlobals::EIGEN as *mut ::core::ffi::c_void);
    free(EIG_l as *mut ::core::ffi::c_void);
    'port_c_scope_9183: {
        i1 = 0 as ::core::ffi::c_int;
        while i1 < 4 as ::core::ffi::c_int {
            'port_c_scope_9197: {
                'port_c_scope_9198: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= CGlobals::l_cal {
                        'port_c_scope_9214: {
                            'port_c_scope_9215: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= CGlobals::atomnum {
                                    'port_c_scope_9235: {
                                        free(
                                            *(*(*CGlobals::Data_MulP.offset(i1 as isize))
                                                .offset(l as isize))
                                            .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(
                                *(*CGlobals::Data_MulP.offset(i1 as isize)).offset(l as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        l += 1;
                    }
                }
                free(*CGlobals::Data_MulP.offset(i1 as isize) as *mut ::core::ffi::c_void);
            }
            i1 += 1;
        }
    }
    free(CGlobals::Data_MulP as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{kSpin, ompi_predefined_communicator_t, ompi_predefined_datatype_t};
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut mode: kSpin;
    }
    unsafe extern "C" {
        pub(super) static mut TNO_MAX: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut E_Range: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut EIGEN: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_VecScale: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Data_MulP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nband: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Spin_Dege: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut switch_Eigen_Newton: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut plane_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut kRange_3mesh: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut kRange_domain: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Valence_Electrons: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_NumOrbs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_core: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut version: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut order_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cc_vec: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_background: [::core::ffi::c_double; 4];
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
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();

pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
