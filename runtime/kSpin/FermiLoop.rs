// Original source: source/FermiLoop.c (FermiLoop.o without -DSIGMAEK, FL.o with -DSIGMAEK).

#![allow(clippy::missing_safety_doc)]
macro_rules! PRINTFF {
    ($($__VA_ARGS__:expr),+ $(,)?) => {{
        printf($($__VA_ARGS__),+);
        fflush(CGlobals::stdout);
    }};
}
extern "C" {

    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn fputs(__s: *const ::core::ffi::c_char, __stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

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
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Gatherv(
        sendbuf: *const ::core::ffi::c_void,
        sendcount: ::core::ffi::c_int,
        sendtype: MPI_Datatype,
        recvbuf: *mut ::core::ffi::c_void,
        recvcounts: *const ::core::ffi::c_int,
        displs: *const ::core::ffi::c_int,
        recvtype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    #[cfg(not(SIGMAEK))]
    fn FermiLoop();
    fn Print_kxyzEig(
        Pdata_s: *mut ::core::ffi::c_char,
        kx: ::core::ffi::c_double,
        ky: ::core::ffi::c_double,
        kz: ::core::ffi::c_double,
        l: ::core::ffi::c_int,
        EIG: ::core::ffi::c_double,
    );
    fn dtime(t: *mut ::core::ffi::c_double);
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
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_logical(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn input_string(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_char,
        defval: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn input_doublev(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_double,
        defval: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_intv(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_int,
        defval: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn read_scfout(argv: *mut *mut ::core::ffi::c_char);
    fn free_scfout();
    fn EigenValue_Problem(
        k1: ::core::ffi::c_double,
        k2: ::core::ffi::c_double,
        k3: ::core::ffi::c_double,
        calc_switch: ::core::ffi::c_int,
    );
    fn Classify_OrbNum(
        ClaOrb: *mut *mut ::core::ffi::c_int,
        An2Spe: *mut *mut ::core::ffi::c_char,
        Print_AtomInfo: ::core::ffi::c_int,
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
pub const asize10: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const Shift_K_Point: ::core::ffi::c_double = 0.0f64;

Port_SIGMAEK_definition! {
#[cfg(SIGMAEK)]
#[no_mangle]
pub unsafe extern "C" fn FermiLoop() -> ::core::ffi::c_int;
#[cfg(not(SIGMAEK))]
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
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
    let mut l2: ::core::ffi::c_int = 0;
    let mut S_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut E_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut size_Tknum: ::core::ffi::c_int = 0;
    let mut S2_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut E2_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T2_knum: ::core::ffi::c_int = 0;
    let mut count_Pair3M: ::core::ffi::c_int = 0;
    let mut i_Cc: ::core::ffi::c_int = 0;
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
    let mut k_xyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EIGEN_MP: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut E1: ::core::ffi::c_double = 0.;
    let mut E2: ::core::ffi::c_double = 0.;
    let mut EF: ::core::ffi::c_double = 0.;
    let mut data1: [::core::ffi::c_double; 5] = [0.; 5];
    let mut data2: [::core::ffi::c_double; 5] = [0.; 5];
    let mut data3: [::core::ffi::c_double; 5] = [0.; 5];
    let mut k_xyz_Cc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EIG_Cc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut MulP_Cc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut Nup: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ndw: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ntheta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Nphi: [::core::ffi::c_double; 2] = [0.; 2];
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut Time_EIG: ::core::ffi::c_double = 0.;
    let mut Time_Contour: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Time_MulP: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut fo_inp: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fo_wf: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut count_hitD: ::core::ffi::c_int = 0;
    let mut i_hitD: ::core::ffi::c_int = 0;
    let mut k_index_hitD: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut k_xyz_domain: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EIGEN_domain: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut frame_hit3M: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    let mut count_hit3M: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut count_T_hit3M: ::core::ffi::c_int = 0;
    let mut EIG_frame3M: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut k_xyz_frame3M: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut pair_hit3M: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut hit_Cc: ::core::ffi::c_int = 0;
    let mut head_Cc: [::core::ffi::c_int; 8] = [0; 8];
    let mut tail_Cc: [::core::ffi::c_int; 8] = [0; 8];
    let mut trace_Cc: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut hit_Total: [::core::ffi::c_int; 2] = [0; 2];
    let mut TNO_MAX: ::core::ffi::c_int = 0;
    let mut ClaOrb_MAX: [::core::ffi::c_int; 2] = [0; 2];
    let mut ClaOrb: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut OrbSym: [[::core::ffi::c_char; 2]; 5] = [[0; 2]; 5];
    let mut OrbName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut An2Spe: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut OrbMulP_Cc: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_Cc: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut i_height: ::core::ffi::c_int = 0;
    let mut k3_height: ::core::ffi::c_int = 0;
    let mut kRange_height: ::core::ffi::c_double = 0.;
    let mut cnt: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut calcBandbyband: ::core::ffi::c_int = 0;
    let mut calcBandMax: ::core::ffi::c_int = 0;
    let mut calcBandMin: ::core::ffi::c_int = 0;
    let mut numK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut recvCount: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut displs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MulP_CcDivision: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut OrbMulP_CcDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_CcDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut sizeMulP: ::core::ffi::c_int = if CGlobals::Spin_Dege != 0 {
        8 as ::core::ffi::c_int
    } else {
        4 as ::core::ffi::c_int
    };
    #[cfg(not(SIGMAEK))]
    {
        CGlobals::mode = ::core::mem::transmute::<
            Option<unsafe extern "C" fn() -> ()>,
            Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
        >(Some(FermiLoop)) as kSpin;
    }
    #[cfg(SIGMAEK)]
    {
        CGlobals::mode = Some(FermiLoop as unsafe extern "C" fn() -> ::core::ffi::c_int);
    }
    #[cfg(not(SIGMAEK))]
    {
        MPI_Init(&raw mut argc, &raw mut argv);
    }
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut num_procs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myrank);
    dtime(&raw mut TStime);
    if myrank == 0 as ::core::ffi::c_int {
        PRINTFF!(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    #[cfg(not(SIGMAEK))]
    {
        sprintf(
            &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
            *argv.offset(1 as ::core::ffi::c_int as isize),
        );
        fp = fopen(
            &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
            b"r\0" as *const u8 as *const ::core::ffi::c_char,
        ) as *mut FILE;
        if fp != NULL.cast::<FILE>() {
            'port_c_scope_27338: {
                fo_inp = 1 as ::core::ffi::c_int;
                if myrank == 0 as ::core::ffi::c_int {
                    PRINTFF!(
                        b"open \"%s\" file... \n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
                    );
                }
                fclose(fp);
            }
        } else {
            'port_c_scope_27339: {
                fo_inp = 0 as ::core::ffi::c_int;
                if myrank == 0 as ::core::ffi::c_int {
                    PRINTFF!(
                        b"Cannot open \"%s\" file.\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    #[cfg(SIGMAEK)]
    {
        fo_inp = 1 as ::core::ffi::c_int;
    }
    if fo_inp == 1 as ::core::ffi::c_int {
        'port_c_scope_26893: {
            input_open(&raw mut CGlobals::fname as *mut ::core::ffi::c_char);
            #[cfg(not(SIGMAEK))]
            {
                input_string(
                    b"Filename.scfout\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                    b"default\0" as *const u8 as *const ::core::ffi::c_char,
                );
                input_string(
                    b"Filename.outdata\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                    b"default\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            r_vec[0 as ::core::ffi::c_int as usize] = -0.5f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 0.5f64;
            input_doublev(
                b"Energy.Range\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut CGlobals::E_Range as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            if CGlobals::E_Range[0 as ::core::ffi::c_int as usize]
                > CGlobals::E_Range[1 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_27247: {
                    d0 = CGlobals::E_Range[0 as ::core::ffi::c_int as usize];
                    CGlobals::E_Range[0 as ::core::ffi::c_int as usize] =
                        CGlobals::E_Range[1 as ::core::ffi::c_int as usize];
                    CGlobals::E_Range[1 as ::core::ffi::c_int as usize] = d0;
                }
            }
            r_vec[0 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec[2 as ::core::ffi::c_int as usize] = 0.0f64;
            input_doublev(
                b"Search.kCentral\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
                &raw mut CGlobals::k_CNT as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            input_int(
                b"Calc.Type.3mesh\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::plane_3mesh,
                1 as ::core::ffi::c_int,
            );
            i_vec2[0 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            i_vec2[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            input_intv(
                b"k-plane.1stStep\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut i_vec as *mut ::core::ffi::c_int,
                &raw mut i_vec2 as *mut ::core::ffi::c_int,
            );
            CGlobals::k1_3mesh = i_vec[0 as ::core::ffi::c_int as usize] - 1 as ::core::ffi::c_int;
            CGlobals::k2_3mesh = i_vec[1 as ::core::ffi::c_int as usize] - 1 as ::core::ffi::c_int;
            r_vec[0 as ::core::ffi::c_int as usize] = 0.5f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 0.5f64;
            input_doublev(
                b"kRange.3mesh\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut CGlobals::kRange_3mesh as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            input_int(
                b"k-plane.height\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut k3_height,
                1 as ::core::ffi::c_int,
            );
            k3_height -= 1;
            input_double(
                b"kRange.height\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut kRange_height,
                0.5f64,
            );
            r_vec[0 as ::core::ffi::c_int as usize] = 1.0f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 1.0f64;
            r_vec[2 as ::core::ffi::c_int as usize] = 1.0f64;
            input_doublev(
                b"MulP.Vec.Scale\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
                &raw mut CGlobals::MulP_VecScale as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            i_vec2[0 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            i_vec2[1 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            input_intv(
                b"k-plane.2ndStep\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut i_vec as *mut ::core::ffi::c_int,
                &raw mut i_vec2 as *mut ::core::ffi::c_int,
            );
            CGlobals::k1_domain = i_vec[0 as ::core::ffi::c_int as usize] - 1 as ::core::ffi::c_int;
            CGlobals::k2_domain = i_vec[1 as ::core::ffi::c_int as usize] - 1 as ::core::ffi::c_int;
            input_logical(
                b"Eigen.Brent\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::switch_Eigen_Newton,
                1 as ::core::ffi::c_int,
            );
            input_int(
                b"Trial.Brent\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut trial_Newton,
                5 as ::core::ffi::c_int,
            );
            if trial_Newton < 2 as ::core::ffi::c_int {
                trial_Newton = 2 as ::core::ffi::c_int;
            }
            input_logical(
                b"Spin.Degenerate\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Spin_Dege,
                0 as ::core::ffi::c_int,
            );
            input_logical(
                b"Calc.Bandbyband\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut calcBandbyband,
                0 as ::core::ffi::c_int,
            );
            input_int(
                b"Calc.Band.Max\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut calcBandMax,
                0 as ::core::ffi::c_int,
            );
            input_int(
                b"Calc.Band.Min\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut calcBandMin,
                0 as ::core::ffi::c_int,
            );
            if calcBandbyband != 0 {
                'port_c_scope_26940: {
                    if calcBandMin == 0 as ::core::ffi::c_int
                        || calcBandMax == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_26943: {
                            PRINTFF!(b"Error: Check the keywords 'Calc.Band.Max' and 'Calc.Band.Min'.\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,);
                            #[cfg(not(SIGMAEK))]
                            {
                                MPI_Finalize();
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    } else if calcBandMax < calcBandMin {
                        'port_c_scope_26946: {
                            let mut tmp: ::core::ffi::c_int = calcBandMin;
                            calcBandMin = calcBandMax;
                            calcBandMax = tmp;
                        }
                    }
                }
            }
            input_close();
        }
    }
    let mut dir: ::core::ffi::c_int = if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
        2 as ::core::ffi::c_int
    } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
        3 as ::core::ffi::c_int
    } else {
        1 as ::core::ffi::c_int
    };
    let mut caseAcute: ::core::ffi::c_int = if CGlobals::rtv[CGlobals::plane_3mesh as usize]
        [1 as ::core::ffi::c_int as usize]
        * CGlobals::rtv[dir as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[CGlobals::plane_3mesh as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[dir as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::rtv[CGlobals::plane_3mesh as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::rtv[dir as usize][3 as ::core::ffi::c_int as usize]
        > 0 as ::core::ffi::c_int as ::core::ffi::c_double
    {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
    #[cfg(not(SIGMAEK))]
    {
        if fo_inp == 1 as ::core::ffi::c_int {
            'port_c_scope_26808: {
                fp = fopen(
                    &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp != NULL.cast::<FILE>() {
                    'port_c_scope_26811: {
                        fo_wf = 1 as ::core::ffi::c_int;
                        if myrank == 0 as ::core::ffi::c_int {
                            PRINTFF!(
                                b"\nInput filename is \"%s\"  \n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                            );
                        }
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_26812: {
                        fo_wf = 0 as ::core::ffi::c_int;
                        if myrank == 0 as ::core::ffi::c_int {
                            PRINTFF!(
                                b"Cannot open *.scfout File. \"%s\" is not found.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
        }
    }
    #[cfg(SIGMAEK)]
    {
        fo_wf = 1 as ::core::ffi::c_int;
    }
    if fo_inp == 1 as ::core::ffi::c_int && fo_wf == 1 as ::core::ffi::c_int {
        'port_c_scope_10938: {
            #[cfg(not(SIGMAEK))]
            {
                sprintf(
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                );
                read_scfout(argv);
            }
            if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
                'port_c_scope_26752: {
                    PRINTFF!(
                        b"Error: \"FermiLoop\" is available only for non-collinear cases.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    #[cfg(not(SIGMAEK))]
                    {
                        MPI_Finalize();
                    }
                    return 0 as ::core::ffi::c_int;
                }
            }
            CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize] = CGlobals::rtv
                [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::k_CNT[0 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * CGlobals::k_CNT[1 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * CGlobals::k_CNT[2 as ::core::ffi::c_int as usize];
            CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize] = CGlobals::rtv
                [1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                * CGlobals::k_CNT[0 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    * CGlobals::k_CNT[1 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    * CGlobals::k_CNT[2 as ::core::ffi::c_int as usize];
            CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize] = CGlobals::rtv
                [1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                * CGlobals::k_CNT[0 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    * CGlobals::k_CNT[1 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    * CGlobals::k_CNT[2 as ::core::ffi::c_int as usize];
            TNO_MAX = 0 as ::core::ffi::c_int;
            'port_c_scope_10946: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_26573: {
                        if TNO_MAX < *CGlobals::Total_NumOrbs.offset(i as isize) {
                            TNO_MAX = *CGlobals::Total_NumOrbs.offset(i as isize);
                        }
                    }
                    i += 1;
                }
            }
            An2Spe = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_10948: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_26530: {
                        let fresh0 = &raw mut *An2Spe.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(asize10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            ClaOrb = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_10950: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_26461: {
                        let fresh1 = &raw mut *ClaOrb.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul((TNO_MAX + 1 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_26463: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= TNO_MAX {
                                *(*ClaOrb.offset(i as isize)).offset(j as isize) =
                                    0 as ::core::ffi::c_int;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            MPI_Barrier(MPI_COMM_WORLD);
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_26424: {
                    Classify_OrbNum(ClaOrb, An2Spe, 1 as ::core::ffi::c_int);
                }
            } else {
                'port_c_scope_26425: {
                    Classify_OrbNum(ClaOrb, An2Spe, 0 as ::core::ffi::c_int);
                }
            }
            ClaOrb_MAX[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            'port_c_scope_10954: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_26362: {
                        'port_c_scope_26363: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= TNO_MAX {
                                'port_c_scope_26367: {
                                    if ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                                        < *(*ClaOrb.offset(i as isize)).offset(j as isize)
                                    {
                                        ClaOrb_MAX[1 as ::core::ffi::c_int as usize] =
                                            *(*ClaOrb.offset(i as isize)).offset(j as isize);
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            ClaOrb_MAX[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            OrbSym[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
                's' as i32 as ::core::ffi::c_char;
            OrbSym[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                '\0' as i32 as ::core::ffi::c_char;
            OrbName = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t).wrapping_mul(
                    (ClaOrb_MAX[1 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                        as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_10959: {
                i = 0 as ::core::ffi::c_int;
                while i <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_25913: {
                        let fresh2 = &raw mut *OrbName.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_char;
                        if i == 0 as ::core::ffi::c_int {
                            'port_c_scope_25917: {
                                *(*OrbName.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                    's' as i32 as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                    (1 as ::core::ffi::c_int + 48 as ::core::ffi::c_int)
                                        as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        } else if i > 0 as ::core::ffi::c_int && i < 4 as ::core::ffi::c_int {
                            'port_c_scope_25920: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_26205: {
                                        ClaOrb_MAX[0 as ::core::ffi::c_int as usize] =
                                            1 as ::core::ffi::c_int;
                                        OrbSym[1 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize] =
                                            'p' as i32 as ::core::ffi::c_char;
                                        OrbSym[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize] =
                                            '\0' as i32 as ::core::ffi::c_char;
                                    }
                                }
                                *(*OrbName.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                    'p' as i32 as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                    (i + 0 as ::core::ffi::c_int + 48 as ::core::ffi::c_int)
                                        as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        } else if i > 3 as ::core::ffi::c_int && i < 9 as ::core::ffi::c_int {
                            'port_c_scope_25923: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_26116: {
                                        ClaOrb_MAX[0 as ::core::ffi::c_int as usize] =
                                            2 as ::core::ffi::c_int;
                                        OrbSym[2 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize] =
                                            'd' as i32 as ::core::ffi::c_char;
                                        OrbSym[2 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize] =
                                            '\0' as i32 as ::core::ffi::c_char;
                                    }
                                }
                                *(*OrbName.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                    'd' as i32 as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                    (i - 3 as ::core::ffi::c_int + 48 as ::core::ffi::c_int)
                                        as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        } else if i > 8 as ::core::ffi::c_int && i < 16 as ::core::ffi::c_int {
                            'port_c_scope_25926: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 3 as ::core::ffi::c_int
                                {
                                    'port_c_scope_26027: {
                                        ClaOrb_MAX[0 as ::core::ffi::c_int as usize] =
                                            3 as ::core::ffi::c_int;
                                        OrbSym[3 as ::core::ffi::c_int as usize]
                                            [0 as ::core::ffi::c_int as usize] =
                                            'f' as i32 as ::core::ffi::c_char;
                                        OrbSym[3 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize] =
                                            '\0' as i32 as ::core::ffi::c_char;
                                    }
                                }
                                *(*OrbName.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                    'f' as i32 as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                    (i - 8 as ::core::ffi::c_int + 48 as ::core::ffi::c_int)
                                        as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        } else {
                            'port_c_scope_25927: {
                                *(*OrbName.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) =
                                    ((i - 15 as ::core::ffi::c_int) / 10 as ::core::ffi::c_int
                                        + 48 as ::core::ffi::c_int)
                                        as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) =
                                    ((i - 15 as ::core::ffi::c_int) % 10 as ::core::ffi::c_int
                                        + 48 as ::core::ffi::c_int)
                                        as ::core::ffi::c_char;
                                *(*OrbName.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        }
                    }
                    i += 1;
                }
            }
            k = 1 as ::core::ffi::c_int;
            'port_c_scope_10961: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_25889: {
                        k += *CGlobals::Total_NumOrbs.offset(i as isize);
                    }
                    i += 1;
                }
            }
            n = k - 1 as ::core::ffi::c_int;
            n2 = 2 as ::core::ffi::c_int * k + 2 as ::core::ffi::c_int;
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_25748: {
                    PRINTFF!(
                        b"########### ORBITAL DATA ##################\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    PRINTFF!(
                        b"ClaOrb_MAX[0]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        ClaOrb_MAX[0 as ::core::ffi::c_int as usize],
                    );
                    PRINTFF!(
                        b"ClaOrb_MAX[1]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        ClaOrb_MAX[1 as ::core::ffi::c_int as usize],
                    );
                    PRINTFF!(
                        b"Total Band (2*n):%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        n2 - 4 as ::core::ffi::c_int,
                    );
                    PRINTFF!(
                        b"Central (%10.6lf %10.6lf %10.6lf)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                        CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                        CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                    );
                    PRINTFF!(
                        b"###########################################\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            size_Tknum = (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                * (k3_height + 1 as ::core::ffi::c_int);
            S_knum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            E_knum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            S2_knum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            E2_knum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            k_xyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_10971: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_25647: {
                        let fresh3 = &raw mut *k_xyz.offset(i as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul((size_Tknum + 1 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::EIGEN = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(n2 as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_10973: {
                i = 0 as ::core::ffi::c_int;
                while i < n2 {
                    *CGlobals::EIGEN.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            EIGEN_MP = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(((size_Tknum + 1 as ::core::ffi::c_int) * n2) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_10975: {
                i = 0 as ::core::ffi::c_int;
                while i < (size_Tknum + 1 as ::core::ffi::c_int) * n2 {
                    *EIGEN_MP.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            if myrank == 0 as ::core::ffi::c_int {
                PRINTFF!(
                    b"########### EIGEN VALUE ###################\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            dtime(&raw mut Stime);
            'port_c_scope_10978: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::k1_3mesh {
                    'port_c_scope_24961: {
                        if CGlobals::k1_3mesh == 0 as ::core::ffi::c_int {
                            'port_c_scope_25493: {
                                k1 = -CGlobals::kRange_3mesh[0 as ::core::ffi::c_int as usize];
                            }
                        } else {
                            'port_c_scope_25494: {
                                k1 = -CGlobals::kRange_3mesh[0 as ::core::ffi::c_int as usize]
                                    + 2.0f64
                                        * CGlobals::kRange_3mesh[0 as ::core::ffi::c_int as usize]
                                        * (2.0f64 * i as ::core::ffi::c_double)
                                        / (2.0f64 * CGlobals::k1_3mesh as ::core::ffi::c_double);
                            }
                        }
                        'port_c_scope_24963: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= CGlobals::k2_3mesh {
                                'port_c_scope_24967: {
                                    if CGlobals::k2_3mesh == 0 as ::core::ffi::c_int {
                                        'port_c_scope_25439: {
                                            k2 = -CGlobals::kRange_3mesh
                                                [1 as ::core::ffi::c_int as usize];
                                        }
                                    } else {
                                        'port_c_scope_25440: {
                                            k2 = -CGlobals::kRange_3mesh
                                                [1 as ::core::ffi::c_int as usize]
                                                + 2.0f64
                                                    * CGlobals::kRange_3mesh
                                                        [1 as ::core::ffi::c_int as usize]
                                                    * (2.0f64 * j as ::core::ffi::c_double)
                                                    / (2.0f64
                                                        * CGlobals::k2_3mesh
                                                            as ::core::ffi::c_double);
                                        }
                                    }
                                    'port_c_scope_24969: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= k3_height {
                                            'port_c_scope_24973: {
                                                if k3_height == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_25396: {
                                                        k3 = 0.0f64;
                                                    }
                                                } else {
                                                    'port_c_scope_25397: {
                                                        k3 = -kRange_height
                                                            + 2.0f64
                                                                * kRange_height
                                                                * (2.0f64
                                                                    * k as ::core::ffi::c_double)
                                                                / (2.0f64
                                                                    * k3_height
                                                                        as ::core::ffi::c_double);
                                                    }
                                                }
                                                if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24977: {
                                                        *(*k_xyz.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k1
                                                            + CGlobals::k_CNT
                                                                [0 as ::core::ffi::c_int as usize]
                                                            + Shift_K_Point;
                                                        *(*k_xyz.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k2
                                                            + CGlobals::k_CNT
                                                                [1 as ::core::ffi::c_int as usize]
                                                            - Shift_K_Point;
                                                        *(*k_xyz.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k3
                                                            + CGlobals::k_CNT
                                                                [2 as ::core::ffi::c_int as usize]
                                                            + 2.0f64 * Shift_K_Point;
                                                    }
                                                } else if CGlobals::plane_3mesh
                                                    == 2 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24980: {
                                                        *(*k_xyz.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k3
                                                            + CGlobals::k_CNT
                                                                [0 as ::core::ffi::c_int as usize]
                                                            + Shift_K_Point;
                                                        *(*k_xyz.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k1
                                                            + CGlobals::k_CNT
                                                                [1 as ::core::ffi::c_int as usize]
                                                            - Shift_K_Point;
                                                        *(*k_xyz.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k2
                                                            + CGlobals::k_CNT
                                                                [2 as ::core::ffi::c_int as usize]
                                                            + 2.0f64 * Shift_K_Point;
                                                    }
                                                } else if CGlobals::plane_3mesh
                                                    == 3 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_24983: {
                                                        *(*k_xyz.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k2
                                                            + CGlobals::k_CNT
                                                                [0 as ::core::ffi::c_int as usize]
                                                            + Shift_K_Point;
                                                        *(*k_xyz.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k3
                                                            + CGlobals::k_CNT
                                                                [1 as ::core::ffi::c_int as usize]
                                                            - Shift_K_Point;
                                                        *(*k_xyz.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (i * (CGlobals::k2_3mesh
                                                                + 1 as ::core::ffi::c_int)
                                                                + j
                                                                + k * (CGlobals::k1_3mesh
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::k2_3mesh
                                                                        + 1 as ::core::ffi::c_int))
                                                                as isize,
                                                        ) = k1
                                                            + CGlobals::k_CNT
                                                                [2 as ::core::ffi::c_int as usize]
                                                            + 2.0f64 * Shift_K_Point;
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
            if size_Tknum > 1 as ::core::ffi::c_int {
                'port_c_scope_24240: {
                    T_knum = size_Tknum;
                    'port_c_scope_24306: {
                        i = 0 as ::core::ffi::c_int;
                        while i < num_procs {
                            'port_c_scope_24803: {
                                if T_knum <= i {
                                    'port_c_scope_24806: {
                                        *S_knum.offset(i as isize) = -(10 as ::core::ffi::c_int);
                                        *E_knum.offset(i as isize) = -(100 as ::core::ffi::c_int);
                                    }
                                } else if T_knum <= num_procs {
                                    'port_c_scope_24809: {
                                        *S_knum.offset(i as isize) = i;
                                        *E_knum.offset(i as isize) = i;
                                    }
                                } else {
                                    'port_c_scope_24810: {
                                        d0 = T_knum as ::core::ffi::c_double
                                            / num_procs as ::core::ffi::c_double;
                                        *S_knum.offset(i as isize) = (i as ::core::ffi::c_double
                                            * (d0 + 0.0001f64))
                                            as ::core::ffi::c_int;
                                        *E_knum.offset(i as isize) = ((i + 1 as ::core::ffi::c_int)
                                            as ::core::ffi::c_double
                                            * (d0 + 0.0001f64))
                                            as ::core::ffi::c_int
                                            - 1 as ::core::ffi::c_int;
                                        if i == num_procs - 1 as ::core::ffi::c_int {
                                            *E_knum.offset(i as isize) =
                                                T_knum - 1 as ::core::ffi::c_int;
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
                    'port_c_scope_24307: {
                        i = *S_knum.offset(myrank as isize);
                        while i <= *E_knum.offset(myrank as isize) {
                            'port_c_scope_24716: {
                                EigenValue_Problem(
                                    *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(i as isize),
                                    *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(i as isize),
                                    *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(i as isize),
                                    0 as ::core::ffi::c_int,
                                );
                                'port_c_scope_24718: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_24722: {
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
                    'port_c_scope_24308: {
                        i = 0 as ::core::ffi::c_int;
                        while i < num_procs {
                            'port_c_scope_24623: {
                                if *S_knum.offset(i as isize) >= 0 as ::core::ffi::c_int {
                                    'port_c_scope_24654: {
                                        cnt = *S_knum.offset(i as isize) * n2;
                                        l = (*E_knum.offset(i as isize)
                                            - *S_knum.offset(i as isize)
                                            + 1 as ::core::ffi::c_int)
                                            * n2;
                                    }
                                } else {
                                    'port_c_scope_24655: {
                                        cnt = 0 as ::core::ffi::c_int;
                                        l = 0 as ::core::ffi::c_int;
                                    }
                                }
                                MPI_Bcast(
                                    EIGEN_MP.offset(cnt as isize) as *mut ::core::ffi::c_void,
                                    l,
                                    MPI_DOUBLE,
                                    i,
                                    MPI_COMM_WORLD,
                                );
                            }
                            i += 1;
                        }
                    }
                    dtime(&raw mut Etime);
                    Time_EIG = Etime - Stime;
                    CGlobals::l_min = 0 as ::core::ffi::c_int;
                    CGlobals::l_max = 0 as ::core::ffi::c_int;
                    EF = (CGlobals::E_Range[1 as ::core::ffi::c_int as usize]
                        + CGlobals::E_Range[0 as ::core::ffi::c_int as usize])
                        / 2 as ::core::ffi::c_int as ::core::ffi::c_double;
                    CGlobals::l_cal = 0 as ::core::ffi::c_int;
                    'port_c_scope_24315: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= 2 as ::core::ffi::c_int * n {
                            'port_c_scope_24425: {
                                E1 = *EIGEN_MP.offset((0 as ::core::ffi::c_int + l) as isize);
                                E2 = *EIGEN_MP.offset((0 as ::core::ffi::c_int + l) as isize);
                                'port_c_scope_24428: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < size_Tknum {
                                        'port_c_scope_24481: {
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
                                if (E1 - EF) * (E2 - EF)
                                    <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                {
                                    'port_c_scope_24431: {
                                        if CGlobals::l_cal == 0 as ::core::ffi::c_int {
                                            'port_c_scope_24434: {
                                                CGlobals::l_cal = 1 as ::core::ffi::c_int;
                                                CGlobals::l_min = l;
                                                CGlobals::l_max = l;
                                            }
                                        } else if CGlobals::l_cal > 0 as ::core::ffi::c_int {
                                            'port_c_scope_24437: {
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
                        'port_c_scope_24384: {
                            CGlobals::l_cal =
                                CGlobals::l_max - CGlobals::l_min + 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_24385: {
                            PRINTFF!(
                                b"Error: No Bands are found.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            #[cfg(not(SIGMAEK))]
                            {
                                MPI_Finalize();
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                    if calcBandbyband != 0 {
                        'port_c_scope_24345: {
                            CGlobals::l_max = if CGlobals::l_max < calcBandMax {
                                CGlobals::l_max
                            } else {
                                calcBandMax
                            };
                            CGlobals::l_min = if CGlobals::l_min > calcBandMin {
                                CGlobals::l_min
                            } else {
                                calcBandMin
                            };
                            CGlobals::l_cal =
                                CGlobals::l_max - CGlobals::l_min + 1 as ::core::ffi::c_int;
                        }
                    }
                    if myrank == 0 as ::core::ffi::c_int {
                        PRINTFF!(
                            b"The number of BANDs %4d (%4d->%4d)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            CGlobals::l_cal,
                            CGlobals::l_min,
                            CGlobals::l_max,
                        );
                    }
                }
            } else if size_Tknum == 1 as ::core::ffi::c_int {
                'port_c_scope_24243: {
                    if calcBandbyband != 0 {
                        'port_c_scope_24250: {
                            CGlobals::l_max = calcBandMax;
                            CGlobals::l_min = calcBandMin;
                            EF = (CGlobals::E_Range[1 as ::core::ffi::c_int as usize]
                                + CGlobals::E_Range[0 as ::core::ffi::c_int as usize])
                                * 0.5f64;
                        }
                    } else {
                        'port_c_scope_24251: {
                            PRINTFF!(b"Error: Bands to calculate should be specified if the first step is omitted.\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,);
                            #[cfg(not(SIGMAEK))]
                            {
                                MPI_Finalize();
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                    Time_EIG = 0.0f64;
                }
            }
            k_index_hitD = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_10981: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_24162: {
                        let fresh4 = &raw mut *k_index_hitD.offset(i as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                ((CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int))
                                    as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_24164: {
                            j = 0 as ::core::ffi::c_int;
                            while j
                                < (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                            {
                                *(*k_index_hitD.offset(i as isize)).offset(j as isize) =
                                    0 as ::core::ffi::c_int;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            k_xyz_domain = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_10983: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_24115: {
                        let fresh5 = &raw mut *k_xyz_domain.offset(i as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    ((CGlobals::k1_domain + 1 as ::core::ffi::c_int)
                                        * (CGlobals::k2_domain + 1 as ::core::ffi::c_int))
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            EIGEN_domain = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    ((CGlobals::k1_domain + 1 as ::core::ffi::c_int)
                        * (CGlobals::k2_domain + 1 as ::core::ffi::c_int))
                        as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            CGlobals::kRange_domain[0 as ::core::ffi::c_int as usize] = 2.0f64
                * CGlobals::kRange_3mesh[0 as ::core::ffi::c_int as usize]
                / (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            CGlobals::kRange_domain[1 as ::core::ffi::c_int as usize] = 2.0f64
                * CGlobals::kRange_3mesh[1 as ::core::ffi::c_int as usize]
                / (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            l = CGlobals::l_max - CGlobals::l_min;
            if l < 1 as ::core::ffi::c_int {
                l = 0 as ::core::ffi::c_int;
            }
            Time_Contour = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((l + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            Time_MulP = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((l + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_10991: {
                i = 0 as ::core::ffi::c_int;
                while i <= l {
                    'port_c_scope_23981: {
                        *Time_Contour.offset(i as isize) =
                            0 as ::core::ffi::c_int as ::core::ffi::c_double;
                        *Time_MulP.offset(i as isize) =
                            0 as ::core::ffi::c_int as ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_23248: {
                    let mut fname_gp: [::core::ffi::c_char; 256] = [0; 256];
                    strcpy(
                        &raw mut fname_gp as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                    );
                    strcat(
                        &raw mut fname_gp as *mut ::core::ffi::c_char,
                        b".plotexample\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fp1 = fopen(
                        &raw mut fname_gp as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fputs(
                        b"Bohr2Ang=1./0.529177249\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
                        'port_c_scope_23848: {
                            fprintf(
                                fp1,
                                b"xc=%f*Bohr2Ang\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp1,
                                b"yc=%f*Bohr2Ang\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                            );
                        }
                    } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
                        'port_c_scope_23851: {
                            fprintf(
                                fp1,
                                b"xc=%f*Bohr2Ang\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp1,
                                b"yc=%f*Bohr2Ang\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                            );
                        }
                    } else if CGlobals::plane_3mesh == 3 as ::core::ffi::c_int {
                        'port_c_scope_23854: {
                            fprintf(
                                fp1,
                                b"xc=%f*Bohr2Ang\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                            );
                            fprintf(
                                fp1,
                                b"yc=%f*Bohr2Ang\n\0" as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                            );
                        }
                    }
                    fputs(
                        b"tics=0.2\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"#reduction=1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"reduction=6\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"linewidth=3\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set size ratio -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set encoding iso\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set xlabel 'k_x (/\\305)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set ylabel 'k_y (/\\305)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set xtics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set ytics tics\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set label 1 center at first xc, yc '+' front\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"#set label 2 center at first xc, yc-0.1 '{/Symbol G}' front\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    'port_c_scope_23267: {
                        l = CGlobals::l_min;
                        while l <= CGlobals::l_max {
                            'port_c_scope_23639: {
                                if l > CGlobals::l_min {
                                    'port_c_scope_23734: {
                                        fputs(
                                            b"re\0" as *const u8 as *const ::core::ffi::c_char,
                                            fp1,
                                        );
                                    }
                                }
                                if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
                                    'port_c_scope_23643: {
                                        fprintf(
                                            fp1,
                                            b"plot '%s.FermiSurf_%d' using ($1*Bohr2Ang):($2*Bohr2Ang) with lines notitle linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                        fprintf(
                                            fp1,
                                            b"replot '%s.Pxyz_%d' every reduction using ($1*Bohr2Ang):($2*Bohr2Ang):4:5 with vectors notitle linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                    }
                                } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
                                    'port_c_scope_23646: {
                                        fprintf(
                                            fp1,
                                            b"plot '%s.FermiSurf_%d' using ($2*Bohr2Ang):($3*Bohr2Ang) with lines notitle linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                        fprintf(
                                            fp1,
                                            b"replot '%s.Pxyz_%d' every reduction using ($2*Bohr2Ang):($3*Bohr2Ang):5:6 with vectors notitle linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                    }
                                } else if CGlobals::plane_3mesh == 3 as ::core::ffi::c_int {
                                    'port_c_scope_23649: {
                                        fprintf(
                                            fp1,
                                            b"plot '%s.FermiSurf_%d' using ($3*Bohr2Ang):($1*Bohr2Ang) with lines notitle linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                        fprintf(
                                            fp1,
                                            b"replot '%s.Pxyz_%d' every reduction using ($3*Bohr2Ang):($1*Bohr2Ang):6:4 with vectors notitle linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                    }
                                }
                            }
                            l += 1;
                        }
                    }
                    fputs(
                        b"pause -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fclose(fp1);
                    PRINTFF!(
                        b"########### CONTOUR CALC ##################\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_23271: {
                        l = CGlobals::l_min;
                        while l <= CGlobals::l_max {
                            'port_c_scope_23563: {
                                strcpy(
                                    &raw mut fname_FS as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                name_Nband(
                                    &raw mut fname_FS as *mut ::core::ffi::c_char,
                                    b".FermiSurf_\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fp1 = fopen(
                                    &raw mut fname_FS as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fclose(fp1);
                            }
                            l += 1;
                        }
                    }
                    'port_c_scope_23272: {
                        j2 = 0 as ::core::ffi::c_int;
                        while j2 <= CGlobals::Spin_Dege {
                            'port_c_scope_23327: {
                                strcpy(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b".AtomMulP\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                if j2 == 1 as ::core::ffi::c_int {
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b"_Dege\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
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
                                'port_c_scope_23334: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_23422: {
                                            strcpy(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b".MulP_\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut *(&raw mut OrbSym
                                                    as *mut [::core::ffi::c_char; 2])
                                                    .offset(i1 as isize)
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            if j2 == 1 as ::core::ffi::c_int {
                                                strcat(
                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                    b"_Dege\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            fp1 = fopen(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            fprintf(
                                                fp1,
                                                b"                                    \n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            fclose(fp1);
                                        }
                                        i1 += 1;
                                    }
                                }
                                'port_c_scope_23335: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_23339: {
                                            strcpy(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b".MulP_\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                *OrbName.offset(i1 as isize),
                                            );
                                            if j2 == 1 as ::core::ffi::c_int {
                                                strcat(
                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                    b"_Dege\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            fp1 = fopen(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            fprintf(
                                                fp1,
                                                b"                                    \n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            fclose(fp1);
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            j2 += 1;
                        }
                    }
                    'port_c_scope_23273: {
                        l = CGlobals::l_min;
                        while l <= CGlobals::l_max {
                            'port_c_scope_23277: {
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
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fclose(fp1);
                            }
                            l += 1;
                        }
                    }
                }
            }
            hit_Total[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            hit_Total[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            'port_c_scope_10995: {
                i_height = 0 as ::core::ffi::c_int;
                while i_height <= k3_height {
                    'port_c_scope_11617: {
                        if k3_height == 0 as ::core::ffi::c_int {
                            'port_c_scope_23191: {
                                k3 = 0.0f64;
                            }
                        } else {
                            'port_c_scope_23192: {
                                k3 = -kRange_height
                                    + 2.0f64
                                        * kRange_height
                                        * (2.0f64 * i_height as ::core::ffi::c_double)
                                        / (2.0f64 * k3_height as ::core::ffi::c_double);
                            }
                        }
                        if myrank == 0 as ::core::ffi::c_int {
                            PRINTFF!(
                                b"  k-height :%4d %10.6lf\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                i_height,
                                k3,
                            );
                        }
                        if calcBandbyband != 0 {
                            'port_c_scope_22835: {
                                if calcBandMax < CGlobals::l_min || calcBandMin > CGlobals::l_max {
                                    'port_c_scope_23087: {
                                        PRINTFF!(
                                            b"Error: No bands are found in the range of %d-%d.\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            calcBandMin,
                                            calcBandMax,
                                        );
                                        #[cfg(not(SIGMAEK))]
                                        {
                                            MPI_Finalize();
                                        }
                                        return 0 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_23088: {
                                        CGlobals::l_max = if CGlobals::l_max < calcBandMax {
                                            CGlobals::l_max
                                        } else {
                                            calcBandMax
                                        };
                                        CGlobals::l_min = if CGlobals::l_min > calcBandMin {
                                            CGlobals::l_min
                                        } else {
                                            calcBandMin
                                        };
                                        CGlobals::l_cal = CGlobals::l_max - CGlobals::l_min
                                            + 1 as ::core::ffi::c_int;
                                    }
                                }
                            }
                        } else {
                            'port_c_scope_22836: {
                                CGlobals::l_min = 0 as ::core::ffi::c_int;
                                CGlobals::l_max = 0 as ::core::ffi::c_int;
                                CGlobals::l_cal = 0 as ::core::ffi::c_int;
                                j = i_height
                                    * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int);
                                'port_c_scope_22841: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_22861: {
                                            E1 = *EIGEN_MP.offset(
                                                ((j + 0 as ::core::ffi::c_int) * n2 + l) as isize,
                                            );
                                            E2 = *EIGEN_MP.offset(
                                                ((j + 0 as ::core::ffi::c_int) * n2 + l) as isize,
                                            );
                                            'port_c_scope_22864: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i
                                                    < (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                        * (CGlobals::k2_3mesh
                                                            + 1 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_22918: {
                                                        if E1
                                                            > *EIGEN_MP
                                                                .offset(((j + i) * n2 + l) as isize)
                                                        {
                                                            E1 = *EIGEN_MP.offset(
                                                                ((j + i) * n2 + l) as isize,
                                                            );
                                                        }
                                                        if E2
                                                            < *EIGEN_MP
                                                                .offset(((j + i) * n2 + l) as isize)
                                                        {
                                                            E2 = *EIGEN_MP.offset(
                                                                ((j + i) * n2 + l) as isize,
                                                            );
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            if (E1 - EF) * (E2 - EF)
                                                <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                            {
                                                'port_c_scope_22867: {
                                                    if CGlobals::l_cal == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_22870: {
                                                            CGlobals::l_cal =
                                                                1 as ::core::ffi::c_int;
                                                            CGlobals::l_min = l;
                                                            CGlobals::l_max = l;
                                                        }
                                                    } else if CGlobals::l_cal
                                                        > 0 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_22873: {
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
                                    CGlobals::l_cal =
                                        CGlobals::l_max - CGlobals::l_min + 1 as ::core::ffi::c_int;
                                }
                            }
                        }
                        if myrank == 0 as ::core::ffi::c_int {
                            PRINTFF!(
                                b"The number of BANDs %4d (%4d->%4d)\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::l_cal,
                                CGlobals::l_min,
                                CGlobals::l_max,
                            );
                        }
                        'port_c_scope_11622: {
                            l = CGlobals::l_min;
                            while l <= CGlobals::l_max {
                                'port_c_scope_11626: {
                                    dtime(&raw mut Stime);
                                    count_hitD = 0 as ::core::ffi::c_int;
                                    k = i_height
                                        * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                        * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int);
                                    if size_Tknum == 1 as ::core::ffi::c_int {
                                        'port_c_scope_22509: {
                                            *(*k_index_hitD
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(count_hitD as isize) = 0 as ::core::ffi::c_int;
                                            *(*k_index_hitD
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(count_hitD as isize) = 0 as ::core::ffi::c_int;
                                            count_hitD = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_22510: {
                                            'port_c_scope_22511: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::k1_3mesh {
                                                    'port_c_scope_22515: {
                                                        'port_c_scope_22516: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < CGlobals::k2_3mesh {
                                                                'port_c_scope_22520: {
                                                                    d0 = *EIGEN_MP
                                                                        .offset(
                                                                            ((i * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int) + j + k) * n2
                                                                                + l) as isize,
                                                                        ) - EF;
                                                                    d1 = *EIGEN_MP
                                                                        .offset(
                                                                            (((i + 1 as ::core::ffi::c_int)
                                                                                * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int) + j + k) * n2 + l)
                                                                                as isize,
                                                                        ) - EF;
                                                                    d2 = *EIGEN_MP
                                                                        .offset(
                                                                            ((i * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                                                                                + (j + 1 as ::core::ffi::c_int) + k) * n2 + l) as isize,
                                                                        ) - EF;
                                                                    d3 = *EIGEN_MP
                                                                        .offset(
                                                                            (((i + 1 as ::core::ffi::c_int)
                                                                                * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                                                                                + (j + 1 as ::core::ffi::c_int) + k) * n2 + l) as isize,
                                                                        ) - EF;
                                                                    if d0 * d1
                                                                        < 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                                                        || d0 * d2
                                                                            < 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                                                        || d1 * d3
                                                                            < 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                                                        || d2 * d3
                                                                            < 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                                                    {
                                                                        'port_c_scope_22527: {
                                                                            *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(count_hitD as isize) = i;
                                                                            *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(count_hitD as isize) = j;
                                                                            count_hitD += 1;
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
                                    }
                                    frame_hit3M = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>()
                                            as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_int;
                                    'port_c_scope_11632: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 4 as ::core::ffi::c_int {
                                            'port_c_scope_22392: {
                                                let fresh6 =
                                                    &raw mut *frame_hit3M.offset(i as isize);
                                                *fresh6 =
                                                    malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_int,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(
                                                                (count_hitD
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as size_t,
                                                            ),
                                                    )
                                                        as *mut *mut ::core::ffi::c_int;
                                                'port_c_scope_22394: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= count_hitD {
                                                        'port_c_scope_22398: {
                                                            k = (CGlobals::k1_domain
                                                                + 1 as ::core::ffi::c_int)
                                                                * (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            let fresh7 = &raw mut *(*frame_hit3M
                                                                .offset(i as isize))
                                                            .offset(j as isize);
                                                            *fresh7 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_int,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        (k + 1
                                                                            as ::core::ffi::c_int)
                                                                            as size_t,
                                                                    ),
                                                            )
                                                                as *mut ::core::ffi::c_int;
                                                            'port_c_scope_22401: {
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 <= k {
                                                                    *(*(*frame_hit3M
                                                                        .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(i2 as isize) =
                                                                        0 as ::core::ffi::c_int;
                                                                    i2 += 1;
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
                                    k_xyz_frame3M =
                                        malloc(
                                            (::core::mem::size_of::<
                                                *mut *mut *mut ::core::ffi::c_double,
                                            >()
                                                as size_t)
                                                .wrapping_mul(4 as size_t),
                                        )
                                            as *mut *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_11634: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 4 as ::core::ffi::c_int {
                                            'port_c_scope_22233: {
                                                let fresh8 =
                                                    &raw mut *k_xyz_frame3M.offset(i as isize);
                                                *fresh8 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(3 as size_t),
                                                )
                                                    as *mut *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_22235: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < 3 as ::core::ffi::c_int {
                                                        'port_c_scope_22239: {
                                                            let fresh9 = &raw mut *(*k_xyz_frame3M
                                                                .offset(i as isize))
                                                            .offset(j as isize);
                                                            *fresh9 = malloc(
                                                                (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        (count_hitD + 1 as ::core::ffi::c_int) as size_t,
                                                                    ),
                                                            ) as *mut *mut ::core::ffi::c_double;
                                                            'port_c_scope_22241: {
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 <= count_hitD {
                                                                    'port_c_scope_22245: {
                                                                        k = (CGlobals::k1_domain + 1 as ::core::ffi::c_int)
                                                                            * (CGlobals::k2_domain + 1 as ::core::ffi::c_int);
                                                                        let fresh10 =
                                                                            &raw mut *(*(*k_xyz_frame3M
                                                                                .offset(
                                                                                    i as isize,
                                                                                ))
                                                                            .offset(j as isize))
                                                                            .offset(i2 as isize);
                                                                        *fresh10 = malloc(
                                                                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                .wrapping_mul((k + 1 as ::core::ffi::c_int) as size_t),
                                                                        ) as *mut ::core::ffi::c_double;
                                                                        'port_c_scope_22248: {
                                                                            j2 = 0 as ::core::ffi::c_int;
                                                                            while j2 <= k {
                                                                                *(*(*(*k_xyz_frame3M.offset(i as isize)).offset(j as isize))
                                                                                    .offset(i2 as isize))
                                                                                    .offset(j2 as isize) = 0.0f64;
                                                                                j2 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    i2 += 1;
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
                                    EIG_frame3M = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_11636: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 4 as ::core::ffi::c_int {
                                            'port_c_scope_22114: {
                                                let fresh11 =
                                                    &raw mut *EIG_frame3M.offset(i as isize);
                                                *fresh11 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (count_hitD + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_22116: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= count_hitD {
                                                        'port_c_scope_22120: {
                                                            k = (CGlobals::k1_domain
                                                                + 1 as ::core::ffi::c_int)
                                                                * (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            let fresh12 = &raw mut *(*EIG_frame3M
                                                                .offset(i as isize))
                                                            .offset(j as isize);
                                                            *fresh12 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        (k + 1
                                                                            as ::core::ffi::c_int)
                                                                            as size_t,
                                                                    ),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                            'port_c_scope_22123: {
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 <= k {
                                                                    *(*(*EIG_frame3M
                                                                        .offset(i as isize))
                                                                    .offset(j as isize))
                                                                    .offset(i2 as isize) = 0.0f64;
                                                                    i2 += 1;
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
                                    count_hit3M = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>()
                                            as size_t)
                                            .wrapping_mul(
                                                (count_hitD + 1 as ::core::ffi::c_int) as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_int;
                                    'port_c_scope_11638: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= count_hitD {
                                            *count_hit3M.offset(i as isize) =
                                                0 as ::core::ffi::c_int;
                                            i += 1;
                                        }
                                    }
                                    count_T_hit3M = 0 as ::core::ffi::c_int;
                                    'port_c_scope_11640: {
                                        i_hitD = 0 as ::core::ffi::c_int;
                                        while i_hitD < count_hitD {
                                            'port_c_scope_19131: {
                                                'port_c_scope_19132: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::k1_domain {
                                                        'port_c_scope_21506: {
                                                            if CGlobals::k1_domain
                                                                == 0 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_22031: {
                                                                    k1 = 0 as ::core::ffi::c_int
                                                                        as ::core::ffi::c_double;
                                                                }
                                                            } else {
                                                                'port_c_scope_22032: {
                                                                    k1 = CGlobals::kRange_domain[0 as ::core::ffi::c_int as usize]
                                                                        * i as ::core::ffi::c_double
                                                                        / CGlobals::k1_domain as ::core::ffi::c_double;
                                                                }
                                                            }
                                                            'port_c_scope_21508: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j <= CGlobals::k2_domain {
                                                                    'port_c_scope_21512: {
                                                                        if CGlobals::k2_domain == 0 as ::core::ffi::c_int {
                                                                            'port_c_scope_21994: {
                                                                                k2 = 0 as ::core::ffi::c_int as ::core::ffi::c_double;
                                                                            }
                                                                        } else {
                                                                            'port_c_scope_21995: {
                                                                                k2 = CGlobals::kRange_domain[1 as ::core::ffi::c_int as usize]
                                                                                    * j as ::core::ffi::c_double
                                                                                    / CGlobals::k2_domain as ::core::ffi::c_double;
                                                                            }
                                                                        }
                                                                        i2 = *(*k_index_hitD
                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(i_hitD as isize)
                                                                            * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                                                                            + *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(i_hitD as isize);
                                                                        if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
                                                                            'port_c_scope_21517: {
                                                                                *(*k_xyz_domain.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = k1
                                                                                    + *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (i2
                                                                                                + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                        ) + Shift_K_Point;
                                                                                *(*k_xyz_domain.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = k2
                                                                                    + *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (i2
                                                                                                + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                        ) - Shift_K_Point;
                                                                                *(*k_xyz_domain.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i2
                                                                                            + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                    ) + 2.0f64 * Shift_K_Point;
                                                                            }
                                                                        } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
                                                                            'port_c_scope_21520: {
                                                                                *(*k_xyz_domain.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i2
                                                                                            + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                    ) + Shift_K_Point;
                                                                                *(*k_xyz_domain.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = k1
                                                                                    + *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (i2
                                                                                                + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                        ) - Shift_K_Point;
                                                                                *(*k_xyz_domain.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = k2
                                                                                    + *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (i2
                                                                                                + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                        ) + 2.0f64 * Shift_K_Point;
                                                                            }
                                                                        } else if CGlobals::plane_3mesh == 3 as ::core::ffi::c_int {
                                                                            'port_c_scope_21523: {
                                                                                *(*k_xyz_domain.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = k2
                                                                                    + *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (i2
                                                                                                + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                        ) + Shift_K_Point;
                                                                                *(*k_xyz_domain.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i2
                                                                                            + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                    ) - Shift_K_Point;
                                                                                *(*k_xyz_domain.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ) = k1
                                                                                    + *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(
                                                                                            (i2
                                                                                                + i_height * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)) as isize,
                                                                                        ) + 2.0f64 * Shift_K_Point;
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
                                                T_knum = (CGlobals::k1_domain
                                                    + 1 as ::core::ffi::c_int)
                                                    * (CGlobals::k2_domain
                                                        + 1 as ::core::ffi::c_int);
                                                'port_c_scope_19134: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < num_procs {
                                                        'port_c_scope_21341: {
                                                            if T_knum <= i {
                                                                'port_c_scope_21344: {
                                                                    *S_knum.offset(i as isize) =
                                                                        -(10 as ::core::ffi::c_int);
                                                                    *E_knum.offset(i as isize) =
                                                                        -(100
                                                                            as ::core::ffi::c_int);
                                                                }
                                                            } else if T_knum <= num_procs {
                                                                'port_c_scope_21347: {
                                                                    *S_knum.offset(i as isize) = i;
                                                                    *E_knum.offset(i as isize) = i;
                                                                }
                                                            } else {
                                                                'port_c_scope_21348: {
                                                                    d0 = T_knum as ::core::ffi::c_double
                                                                        / num_procs as ::core::ffi::c_double;
                                                                    *S_knum.offset(i as isize) = (i
                                                                        as ::core::ffi::c_double
                                                                        * (d0 + 0.0001f64))
                                                                        as ::core::ffi::c_int;
                                                                    *E_knum.offset(i as isize) = ((i
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as ::core::ffi::c_double
                                                                        * (d0 + 0.0001f64))
                                                                        as ::core::ffi::c_int
                                                                        - 1 as ::core::ffi::c_int;
                                                                    if i == num_procs
                                                                        - 1 as ::core::ffi::c_int
                                                                    {
                                                                        *E_knum.offset(i as isize) = T_knum
                                                                            - 1 as ::core::ffi::c_int;
                                                                    }
                                                                    if *E_knum.offset(i as isize)
                                                                        < 0 as ::core::ffi::c_int
                                                                    {
                                                                        *E_knum
                                                                            .offset(i as isize) =
                                                                            0 as ::core::ffi::c_int;
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_19135: {
                                                    i = *S_knum.offset(myrank as isize);
                                                    while i <= *E_knum.offset(myrank as isize) {
                                                        'port_c_scope_21275: {
                                                            EigenValue_Problem(
                                                                *(*k_xyz_domain.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i as isize),
                                                                *(*k_xyz_domain.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i as isize),
                                                                *(*k_xyz_domain.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i as isize),
                                                                0 as ::core::ffi::c_int,
                                                            );
                                                            *EIGEN_domain.offset(i as isize) =
                                                                *CGlobals::EIGEN.offset(l as isize);
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_19136: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < num_procs {
                                                        'port_c_scope_21189: {
                                                            if *S_knum.offset(i as isize)
                                                                >= 0 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_21220: {
                                                                    cnt =
                                                                        *S_knum.offset(i as isize);
                                                                    m = *E_knum.offset(i as isize)
                                                                        - *S_knum
                                                                            .offset(i as isize)
                                                                        + 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_21221: {
                                                                    cnt = 0 as ::core::ffi::c_int;
                                                                    m = 0 as ::core::ffi::c_int;
                                                                }
                                                            }
                                                            MPI_Bcast(
                                                                EIGEN_domain.offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_19137: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::k1_domain {
                                                        'port_c_scope_21141: {
                                                            'port_c_scope_21142: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j <= CGlobals::k2_domain {
                                                                    *(*(*frame_hit3M.offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(i_hitD as isize))
                                                                        .offset(
                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                        ) = 0 as ::core::ffi::c_int;
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_19138: {
                                                    m = *S_knum.offset(myrank as isize);
                                                    while m <= *E_knum.offset(myrank as isize) {
                                                        'port_c_scope_20800: {
                                                            i = m
                                                                / (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            j = m
                                                                % (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            if j < CGlobals::k2_domain {
                                                                'port_c_scope_20805: {
                                                                    if *EIGEN_domain
                                                                        .offset(
                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                        ) <= EF
                                                                        && *EIGEN_domain
                                                                            .offset(
                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j
                                                                                    + 1 as ::core::ffi::c_int) as isize,
                                                                            ) >= EF
                                                                        || *EIGEN_domain
                                                                            .offset(
                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                            ) >= EF
                                                                            && *EIGEN_domain
                                                                                .offset(
                                                                                    (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j
                                                                                        + 1 as ::core::ffi::c_int) as isize,
                                                                                ) <= EF
                                                                    {
                                                                        'port_c_scope_20808: {
                                                                            'port_c_scope_20809: {
                                                                                k = 0 as ::core::ffi::c_int;
                                                                                while k < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_20957: {
                                                                                        data1[k as usize] = *(*k_xyz_domain.offset(k as isize))
                                                                                            .offset(
                                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                            );
                                                                                        data2[k as usize] = *(*k_xyz_domain.offset(k as isize))
                                                                                            .offset(
                                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j
                                                                                                    + 1 as ::core::ffi::c_int) as isize,
                                                                                            );
                                                                                    }
                                                                                    k += 1;
                                                                                }
                                                                            }
                                                                            func_Brent(
                                                                                &raw mut data1 as *mut ::core::ffi::c_double,
                                                                                *EIGEN_domain
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ),
                                                                                &raw mut data2 as *mut ::core::ffi::c_double,
                                                                                *EIGEN_domain
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j
                                                                                            + 1 as ::core::ffi::c_int) as isize,
                                                                                    ),
                                                                                &raw mut data3 as *mut ::core::ffi::c_double,
                                                                                &raw mut E1,
                                                                                EF,
                                                                                l,
                                                                                trial_Newton,
                                                                            );
                                                                            *(*(*frame_hit3M.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(i_hitD as isize))
                                                                                .offset(
                                                                                    (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                ) = 1 as ::core::ffi::c_int;
                                                                            'port_c_scope_20812: {
                                                                                k = 0 as ::core::ffi::c_int;
                                                                                while k < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_20841: {
                                                                                        *(*(*(*k_xyz_frame3M
                                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(i_hitD as isize))
                                                                                            .offset(
                                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                            ) = data3[k as usize];
                                                                                    }
                                                                                    k += 1;
                                                                                }
                                                                            }
                                                                            *(*(*EIG_frame3M.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(i_hitD as isize))
                                                                                .offset(
                                                                                    (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                ) = E1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                                'port_c_scope_19139: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::k1_domain {
                                                        'port_c_scope_20752: {
                                                            'port_c_scope_20753: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j <= CGlobals::k2_domain {
                                                                    *(*(*frame_hit3M.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(i_hitD as isize))
                                                                        .offset(
                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                        ) = 0 as ::core::ffi::c_int;
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_19140: {
                                                    m = *S_knum.offset(myrank as isize);
                                                    while m <= *E_knum.offset(myrank as isize) {
                                                        'port_c_scope_20407: {
                                                            i = m
                                                                / (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            j = m
                                                                % (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            if i < CGlobals::k1_domain {
                                                                'port_c_scope_20412: {
                                                                    if *EIGEN_domain
                                                                        .offset(
                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                        ) <= EF
                                                                        && *EIGEN_domain
                                                                            .offset(
                                                                                ((i + 1 as ::core::ffi::c_int)
                                                                                    * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                            ) >= EF
                                                                        || *EIGEN_domain
                                                                            .offset(
                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                            ) >= EF
                                                                            && *EIGEN_domain
                                                                                .offset(
                                                                                    ((i + 1 as ::core::ffi::c_int)
                                                                                        * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                ) <= EF
                                                                    {
                                                                        'port_c_scope_20415: {
                                                                            'port_c_scope_20416: {
                                                                                k = 0 as ::core::ffi::c_int;
                                                                                while k < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_20565: {
                                                                                        data1[k as usize] = *(*k_xyz_domain.offset(k as isize))
                                                                                            .offset(
                                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                            );
                                                                                        data2[k as usize] = *(*k_xyz_domain.offset(k as isize))
                                                                                            .offset(
                                                                                                ((i + 1 as ::core::ffi::c_int)
                                                                                                    * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                            );
                                                                                    }
                                                                                    k += 1;
                                                                                }
                                                                            }
                                                                            func_Brent(
                                                                                &raw mut data1 as *mut ::core::ffi::c_double,
                                                                                *EIGEN_domain
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ),
                                                                                &raw mut data2 as *mut ::core::ffi::c_double,
                                                                                *EIGEN_domain
                                                                                    .offset(
                                                                                        ((i + 1 as ::core::ffi::c_int)
                                                                                            * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                    ),
                                                                                &raw mut data3 as *mut ::core::ffi::c_double,
                                                                                &raw mut E1,
                                                                                EF,
                                                                                l,
                                                                                trial_Newton,
                                                                            );
                                                                            *(*(*frame_hit3M.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(i_hitD as isize))
                                                                                .offset(
                                                                                    (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                ) = 1 as ::core::ffi::c_int;
                                                                            'port_c_scope_20419: {
                                                                                k = 0 as ::core::ffi::c_int;
                                                                                while k < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_20448: {
                                                                                        *(*(*(*k_xyz_frame3M
                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(i_hitD as isize))
                                                                                            .offset(
                                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                            ) = data3[k as usize];
                                                                                    }
                                                                                    k += 1;
                                                                                }
                                                                            }
                                                                            *(*(*EIG_frame3M.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(i_hitD as isize))
                                                                                .offset(
                                                                                    (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                ) = E1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                                'port_c_scope_19141: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::k1_domain {
                                                        'port_c_scope_20359: {
                                                            'port_c_scope_20360: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j <= CGlobals::k2_domain {
                                                                    *(*(*frame_hit3M.offset(3 as ::core::ffi::c_int as isize))
                                                                        .offset(i_hitD as isize))
                                                                        .offset(
                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                        ) = 0 as ::core::ffi::c_int;
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_19142: {
                                                    m = *S_knum.offset(myrank as isize);
                                                    while m <= *E_knum.offset(myrank as isize) {
                                                        'port_c_scope_19956: {
                                                            i = m
                                                                / (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            j = m
                                                                % (CGlobals::k2_domain
                                                                    + 1 as ::core::ffi::c_int);
                                                            if i < CGlobals::k1_domain
                                                                && j < CGlobals::k2_domain
                                                            {
                                                                'port_c_scope_19961: {
                                                                    if caseAcute != 0 {
                                                                        'port_c_scope_20256: {
                                                                            i1 = i + 1 as ::core::ffi::c_int;
                                                                            j1 = j;
                                                                            i2 = i;
                                                                            j2 = j + 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_20257: {
                                                                            i1 = i;
                                                                            j1 = j;
                                                                            i2 = i + 1 as ::core::ffi::c_int;
                                                                            j2 = j + 1 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                    if *EIGEN_domain
                                                                        .offset(
                                                                            (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                        ) <= EF
                                                                        && *EIGEN_domain
                                                                            .offset(
                                                                                (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                            ) >= EF
                                                                        || *EIGEN_domain
                                                                            .offset(
                                                                                (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                            ) >= EF
                                                                            && *EIGEN_domain
                                                                                .offset(
                                                                                    (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                ) <= EF
                                                                    {
                                                                        'port_c_scope_19965: {
                                                                            'port_c_scope_19966: {
                                                                                k = 0 as ::core::ffi::c_int;
                                                                                while k < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_20121: {
                                                                                        data1[k as usize] = *(*k_xyz_domain.offset(k as isize))
                                                                                            .offset(
                                                                                                (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                            );
                                                                                        data2[k as usize] = *(*k_xyz_domain.offset(k as isize))
                                                                                            .offset(
                                                                                                (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                            );
                                                                                    }
                                                                                    k += 1;
                                                                                }
                                                                            }
                                                                            func_Brent(
                                                                                &raw mut data1 as *mut ::core::ffi::c_double,
                                                                                *EIGEN_domain
                                                                                    .offset(
                                                                                        (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                    ),
                                                                                &raw mut data2 as *mut ::core::ffi::c_double,
                                                                                *EIGEN_domain
                                                                                    .offset(
                                                                                        (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                    ),
                                                                                &raw mut data3 as *mut ::core::ffi::c_double,
                                                                                &raw mut E1,
                                                                                EF,
                                                                                l,
                                                                                trial_Newton,
                                                                            );
                                                                            *(*(*frame_hit3M.offset(3 as ::core::ffi::c_int as isize))
                                                                                .offset(i_hitD as isize))
                                                                                .offset(
                                                                                    (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                ) = 1 as ::core::ffi::c_int;
                                                                            'port_c_scope_19969: {
                                                                                k = 0 as ::core::ffi::c_int;
                                                                                while k < 3 as ::core::ffi::c_int {
                                                                                    'port_c_scope_19999: {
                                                                                        *(*(*(*k_xyz_frame3M
                                                                                            .offset(3 as ::core::ffi::c_int as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(i_hitD as isize))
                                                                                            .offset(
                                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                            ) = data3[k as usize];
                                                                                    }
                                                                                    k += 1;
                                                                                }
                                                                            }
                                                                            *(*(*EIG_frame3M.offset(3 as ::core::ffi::c_int as isize))
                                                                                .offset(i_hitD as isize))
                                                                                .offset(
                                                                                    (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                ) = E1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
                                                'port_c_scope_19143: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < num_procs {
                                                        'port_c_scope_19341: {
                                                            if *S_knum.offset(i as isize)
                                                                >= 0 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_19901: {
                                                                    cnt =
                                                                        *S_knum.offset(i as isize);
                                                                    m = *E_knum.offset(i as isize)
                                                                        - *S_knum
                                                                            .offset(i as isize)
                                                                        + 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_19902: {
                                                                    cnt = 0 as ::core::ffi::c_int;
                                                                    m = 0 as ::core::ffi::c_int;
                                                                }
                                                            }
                                                            MPI_Bcast(
                                                                (*(*EIG_frame3M.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*EIG_frame3M.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*EIG_frame3M.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*frame_hit3M.offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_INT,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*frame_hit3M.offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_INT,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*(*k_xyz_frame3M.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_DOUBLE,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                            MPI_Bcast(
                                                                (*(*frame_hit3M.offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(i_hitD as isize))
                                                                .offset(cnt as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                                m,
                                                                MPI_INT,
                                                                i,
                                                                MPI_COMM_WORLD,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                *count_hit3M.offset(i_hitD as isize) =
                                                    0 as ::core::ffi::c_int;
                                                'port_c_scope_19145: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= CGlobals::k2_domain {
                                                        'port_c_scope_19273: {
                                                            'port_c_scope_19274: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < CGlobals::k1_domain {
                                                                    'port_c_scope_19278: {
                                                                        if *(*(*frame_hit3M
                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(i_hitD as isize))
                                                                            .offset(
                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                            ) == 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_19281: {
                                                                                let fresh13 = &raw mut *count_hit3M.offset(i_hitD as isize);
                                                                                *fresh13 += 1;
                                                                                count_T_hit3M += 1;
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
                                                'port_c_scope_19146: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i <= CGlobals::k1_domain {
                                                        'port_c_scope_19212: {
                                                            'port_c_scope_19213: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < CGlobals::k2_domain {
                                                                    'port_c_scope_19217: {
                                                                        if *(*(*frame_hit3M
                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(i_hitD as isize))
                                                                            .offset(
                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                            ) == 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_19220: {
                                                                                let fresh14 = &raw mut *count_hit3M.offset(i_hitD as isize);
                                                                                *fresh14 += 1;
                                                                                count_T_hit3M += 1;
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
                                                'port_c_scope_19147: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::k1_domain {
                                                        'port_c_scope_19151: {
                                                            'port_c_scope_19152: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < CGlobals::k2_domain {
                                                                    'port_c_scope_19156: {
                                                                        if *(*(*frame_hit3M
                                                                            .offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(i_hitD as isize))
                                                                            .offset(
                                                                                (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                            ) == 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_19159: {
                                                                                let fresh15 = &raw mut *count_hit3M.offset(i_hitD as isize);
                                                                                *fresh15 += 1;
                                                                                count_T_hit3M += 1;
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
                                            i_hitD += 1;
                                        }
                                    }
                                    pair_hit3M = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_int>()
                                            as size_t)
                                            .wrapping_mul(
                                                (count_T_hit3M + 1 as ::core::ffi::c_int) as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_int;
                                    'port_c_scope_11642: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= count_T_hit3M {
                                            'port_c_scope_19065: {
                                                let fresh16 =
                                                    &raw mut *pair_hit3M.offset(i as isize);
                                                *fresh16 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_int>()
                                                        as size_t)
                                                        .wrapping_mul(8 as size_t),
                                                )
                                                    as *mut ::core::ffi::c_int;
                                                'port_c_scope_19067: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < 6 as ::core::ffi::c_int {
                                                        'port_c_scope_19071: {
                                                            *(*pair_hit3M.offset(i as isize))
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
                                    count_Pair3M = 0 as ::core::ffi::c_int;
                                    'port_c_scope_11644: {
                                        i_hitD = 0 as ::core::ffi::c_int;
                                        while i_hitD < count_hitD {
                                            'port_c_scope_16847: {
                                                'port_c_scope_16848: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::k1_domain {
                                                        'port_c_scope_16852: {
                                                            'port_c_scope_16853: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < CGlobals::k2_domain {
                                                                    'port_c_scope_16857: {
                                                                        i1 = i + 1
                                                                            as ::core::ffi::c_int;
                                                                        j1 = j;
                                                                        i2 = i;
                                                                        j2 = j + 1
                                                                            as ::core::ffi::c_int;
                                                                        if caseAcute != 0 {
                                                                            'port_c_scope_16864: {
                                                                                if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                    ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_18406: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j1;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i2;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                    ) == 0 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_18409: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i2;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                    ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_18412: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j1;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else {
                                                                                    'port_c_scope_18413: {}
                                                                                }
                                                                                if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                    ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_17878: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j2;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i1;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                    ) == 0 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_17881: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i1;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                    ) == 1 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0 as ::core::ffi::c_int
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 1 as ::core::ffi::c_int
                                                                                {
                                                                                    'port_c_scope_17884: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j2;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else {
                                                                                    'port_c_scope_17885: {}
                                                                                }
                                                                            }
                                                                        } else {
                                                                            'port_c_scope_16865: {
                                                                                if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                    ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0
                                                                                {
                                                                                    'port_c_scope_17373: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j1;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i1;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                    ) == 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                {
                                                                                    'port_c_scope_17376: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i1;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j1) as isize,
                                                                                    ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i1 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                {
                                                                                    'port_c_scope_17379: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j1;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                }
                                                                                if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                    ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0
                                                                                {
                                                                                    'port_c_scope_16869: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j2;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i2;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                    ) == 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                {
                                                                                    'port_c_scope_16872: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 2
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i2;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j;
                                                                                        count_Pair3M += 1;
                                                                                    }
                                                                                } else if *(*(*frame_hit3M
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_hitD as isize))
                                                                                    .offset(
                                                                                        (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j2) as isize,
                                                                                    ) != 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i2 * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) == 0
                                                                                    && *(*(*frame_hit3M
                                                                                        .offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i_hitD as isize))
                                                                                        .offset(
                                                                                            (i * (CGlobals::k2_domain + 1 as ::core::ffi::c_int) + j) as isize,
                                                                                        ) != 0
                                                                                {
                                                                                    'port_c_scope_16875: {
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize) = 3
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(3 as ::core::ffi::c_int as isize) = j;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(4 as ::core::ffi::c_int as isize) = 1
                                                                                            as ::core::ffi::c_int;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(5 as ::core::ffi::c_int as isize) = i_hitD;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(6 as ::core::ffi::c_int as isize) = i;
                                                                                        *(*pair_hit3M.offset(count_Pair3M as isize))
                                                                                            .offset(7 as ::core::ffi::c_int as isize) = j2;
                                                                                        count_Pair3M += 1;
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
                                            }
                                            i_hitD += 1;
                                        }
                                    }
                                    trace_Cc = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(
                                                (count_Pair3M * 2 as ::core::ffi::c_int
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_int;
                                    'port_c_scope_11646: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= count_Pair3M * 2 as ::core::ffi::c_int {
                                            *trace_Cc.offset(i as isize) = 0 as ::core::ffi::c_int;
                                            i += 1;
                                        }
                                    }
                                    k_xyz_Cc = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(3 as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_11648: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 3 as ::core::ffi::c_int {
                                            'port_c_scope_16768: {
                                                let fresh17 = &raw mut *k_xyz_Cc.offset(i as isize);
                                                *fresh17 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            (count_Pair3M * 2 as ::core::ffi::c_int
                                                                + 1 as ::core::ffi::c_int) as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            i += 1;
                                        }
                                    }
                                    EIG_Cc = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (count_Pair3M * 2 as ::core::ffi::c_int
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    strcpy(
                                        &raw mut fname_FS as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                    );
                                    name_Nband(
                                        &raw mut fname_FS as *mut ::core::ffi::c_char,
                                        b".FermiSurf_\0" as *const u8 as *const ::core::ffi::c_char
                                            as *mut ::core::ffi::c_char,
                                        l,
                                    );
                                    fp1 = fopen(
                                        &raw mut fname_FS as *mut ::core::ffi::c_char,
                                        b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    head_Cc[0 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    head_Cc[1 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    head_Cc[2 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    head_Cc[3 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    tail_Cc[0 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    tail_Cc[1 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    tail_Cc[2 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    tail_Cc[3 as ::core::ffi::c_int as usize] =
                                        0 as ::core::ffi::c_int;
                                    i_Cc = 0 as ::core::ffi::c_int;
                                    'port_c_scope_11662: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < count_Pair3M {
                                            'port_c_scope_15331: {
                                                if *trace_Cc.offset(i as isize)
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_15334: {
                                                        'port_c_scope_15335: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < 2 as ::core::ffi::c_int {
                                                                'port_c_scope_16341: {
                                                                    i1 = *(*pair_hit3M.offset(i as isize))
                                                                        .offset(
                                                                            (4 as ::core::ffi::c_int * j + 2 as ::core::ffi::c_int)
                                                                                as isize,
                                                                        ) * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                        + *(*pair_hit3M.offset(i as isize))
                                                                            .offset(
                                                                                (4 as ::core::ffi::c_int * j + 3 as ::core::ffi::c_int)
                                                                                    as isize,
                                                                            );
                                                                    *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(i1 as isize);
                                                                    *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(i1 as isize);
                                                                    *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(i1 as isize);
                                                                    *EIG_Cc.offset(i_Cc as isize) = *(*(*EIG_frame3M
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(
                                                                            *(*pair_hit3M.offset(i as isize))
                                                                                .offset(
                                                                                    (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                                                        as isize,
                                                                                ) as isize,
                                                                        ))
                                                                        .offset(i1 as isize);
                                                                    if myrank
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_16352: {
                                                                            Print_kxyzEig(
                                                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_Cc as isize),
                                                                                *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_Cc as isize),
                                                                                *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(i_Cc as isize),
                                                                                l,
                                                                                *EIG_Cc.offset(i_Cc as isize),
                                                                            );
                                                                            fprintf(
                                                                                fp1,
                                                                                b"%s \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                            );
                                                                            fputs(
                                                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                fp1,
                                                                            );
                                                                        }
                                                                    }
                                                                    i_Cc += 1;
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                        head_Cc[0 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        head_Cc[1 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        head_Cc[2 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    2 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        head_Cc[3 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    3 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        tail_Cc[0 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    4 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        tail_Cc[1 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    5 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        tail_Cc[2 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    6 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        tail_Cc[3 as ::core::ffi::c_int as usize] =
                                                            *(*pair_hit3M.offset(i as isize))
                                                                .offset(
                                                                    7 as ::core::ffi::c_int
                                                                        as isize,
                                                                );
                                                        *trace_Cc.offset(i as isize) =
                                                            1 as ::core::ffi::c_int;
                                                        loop {
                                                            'port_c_scope_15361: {
                                                                hit_Cc = 0 as ::core::ffi::c_int;
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 < count_Pair3M {
                                                                    if *trace_Cc.offset(i2 as isize)
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_15727: {
                                                                            'port_c_scope_15728: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < 2 as ::core::ffi::c_int {
                                                                                    if *(*pair_hit3M.offset(i2 as isize))
                                                                                        .offset(
                                                                                            (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                                                                                as isize,
                                                                                        ) == tail_Cc[0 as ::core::ffi::c_int as usize]
                                                                                        && *(*pair_hit3M.offset(i2 as isize))
                                                                                            .offset(
                                                                                                (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ) == tail_Cc[1 as ::core::ffi::c_int as usize]
                                                                                        && *(*pair_hit3M.offset(i2 as isize))
                                                                                            .offset(
                                                                                                (4 as ::core::ffi::c_int * j + 2 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ) == tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                        && *(*pair_hit3M.offset(i2 as isize))
                                                                                            .offset(
                                                                                                (4 as ::core::ffi::c_int * j + 3 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ) == tail_Cc[3 as ::core::ffi::c_int as usize]
                                                                                    {
                                                                                        tail_Cc[0 as ::core::ffi::c_int as usize] = *(*pair_hit3M
                                                                                            .offset(i2 as isize))
                                                                                            .offset(
                                                                                                (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                                                                                    + 0 as ::core::ffi::c_int) as isize,
                                                                                            );
                                                                                        tail_Cc[1 as ::core::ffi::c_int as usize] = *(*pair_hit3M
                                                                                            .offset(i2 as isize))
                                                                                            .offset(
                                                                                                (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                                                                                    + 1 as ::core::ffi::c_int) as isize,
                                                                                            );
                                                                                        tail_Cc[2 as ::core::ffi::c_int as usize] = *(*pair_hit3M
                                                                                            .offset(i2 as isize))
                                                                                            .offset(
                                                                                                (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                                                                                    + 2 as ::core::ffi::c_int) as isize,
                                                                                            );
                                                                                        tail_Cc[3 as ::core::ffi::c_int as usize] = *(*pair_hit3M
                                                                                            .offset(i2 as isize))
                                                                                            .offset(
                                                                                                (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                                                                                    + 3 as ::core::ffi::c_int) as isize,
                                                                                            );
                                                                                        *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                                            .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(
                                                                                                (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                                    * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                                    + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                            );
                                                                                        *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                                            .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(
                                                                                                (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                                    * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                                    + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                            );
                                                                                        *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                                            .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(
                                                                                                (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                                    * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                                    + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                            );
                                                                                        *EIG_Cc.offset(i_Cc as isize) = *(*(*EIG_frame3M
                                                                                            .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                            .offset(
                                                                                                (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                                    * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                                    + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                            );
                                                                                        if myrank == 0 as ::core::ffi::c_int {
                                                                                            'port_c_scope_15762: {
                                                                                                Print_kxyzEig(
                                                                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                                    *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(i_Cc as isize),
                                                                                                    *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                                        .offset(i_Cc as isize),
                                                                                                    *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(i_Cc as isize),
                                                                                                    l,
                                                                                                    *EIG_Cc.offset(i_Cc as isize),
                                                                                                );
                                                                                                fprintf(
                                                                                                    fp1,
                                                                                                    b"%s \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                                );
                                                                                                fputs(
                                                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    fp1,
                                                                                                );
                                                                                            }
                                                                                        }
                                                                                        hit_Cc = 1 as ::core::ffi::c_int;
                                                                                        i_Cc += 1;
                                                                                        *trace_Cc.offset(i2 as isize) = 1 as ::core::ffi::c_int;
                                                                                        break;
                                                                                    } else {
                                                                                        j += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                    if hit_Cc
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        break;
                                                                    }
                                                                    i2 += 1;
                                                                }
                                                            }
                                                            if hit_Cc == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_15429: {
                                                                    if func_periodicity(
                                                                        &raw mut tail_Cc as *mut ::core::ffi::c_int,
                                                                        count_Pair3M,
                                                                        trace_Cc,
                                                                        k_index_hitD,
                                                                        pair_hit3M,
                                                                        CGlobals::k1_domain,
                                                                        CGlobals::k2_domain,
                                                                    ) > 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_15432: {
                                                                            *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                                .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(
                                                                                    (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                        * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                        + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                );
                                                                            *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                                .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(
                                                                                    (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                        * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                        + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                );
                                                                            *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(i_Cc as isize) = *(*(*(*k_xyz_frame3M
                                                                                .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(
                                                                                    (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                        * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                        + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                );
                                                                            *EIG_Cc.offset(i_Cc as isize) = *(*(*EIG_frame3M
                                                                                .offset(tail_Cc[0 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(tail_Cc[1 as ::core::ffi::c_int as usize] as isize))
                                                                                .offset(
                                                                                    (tail_Cc[2 as ::core::ffi::c_int as usize]
                                                                                        * (CGlobals::k2_domain + 1 as ::core::ffi::c_int)
                                                                                        + tail_Cc[3 as ::core::ffi::c_int as usize]) as isize,
                                                                                );
                                                                            if myrank == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_15446: {
                                                                                    Print_kxyzEig(
                                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                        *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(i_Cc as isize),
                                                                                        *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(i_Cc as isize),
                                                                                        *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(i_Cc as isize),
                                                                                        l,
                                                                                        *EIG_Cc.offset(i_Cc as isize),
                                                                                    );
                                                                                    fprintf(
                                                                                        fp1,
                                                                                        b"%s \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                    );
                                                                                    fputs(
                                                                                        b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        fp1,
                                                                                    );
                                                                                }
                                                                            }
                                                                            hit_Cc = 1 as ::core::ffi::c_int;
                                                                            i_Cc += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            if hit_Cc == 0 as ::core::ffi::c_int
                                                                || tail_Cc[0 as ::core::ffi::c_int
                                                                    as usize]
                                                                    == head_Cc[0
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                    && tail_Cc[1
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        == head_Cc[1
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                    && tail_Cc[2
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        == head_Cc[2
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                    && tail_Cc[3
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        == head_Cc[3
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                            {
                                                                break;
                                                            }
                                                        }
                                                        if myrank == 0 as ::core::ffi::c_int {
                                                            fprintf(
                                                                fp1,
                                                                b"\n\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                        }
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    if myrank == 0 as ::core::ffi::c_int {
                                        'port_c_scope_15277: {
                                            fclose(fp1);
                                            PRINTFF!(
                                                b" l=%4d,   k_points:%4d (array:%4d)\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                l,
                                                i_Cc,
                                                2 as ::core::ffi::c_int * count_Pair3M
                                                    + 1 as ::core::ffi::c_int,
                                            );
                                            PRINTFF!(
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                    dtime(&raw mut Etime);
                                    *Time_Contour.offset((l - CGlobals::l_min) as isize) +=
                                        Etime - Stime;
                                    dtime(&raw mut Stime);
                                    if i_Cc > 0 as ::core::ffi::c_int {
                                        'port_c_scope_11992: {
                                            T2_knum = i_Cc;
                                            'port_c_scope_11994: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < num_procs {
                                                    'port_c_scope_15095: {
                                                        if T2_knum <= i {
                                                            'port_c_scope_15098: {
                                                                *S2_knum.offset(i as isize) =
                                                                    -(10 as ::core::ffi::c_int);
                                                                *E2_knum.offset(i as isize) =
                                                                    -(100 as ::core::ffi::c_int);
                                                            }
                                                        } else if T2_knum <= num_procs {
                                                            'port_c_scope_15101: {
                                                                *S2_knum.offset(i as isize) = i;
                                                                *E2_knum.offset(i as isize) = i;
                                                            }
                                                        } else {
                                                            'port_c_scope_15102: {
                                                                d0 = T2_knum
                                                                    as ::core::ffi::c_double
                                                                    / num_procs
                                                                        as ::core::ffi::c_double;
                                                                *S2_knum.offset(i as isize) = (i
                                                                    as ::core::ffi::c_double
                                                                    * (d0 + 0.0001f64))
                                                                    as ::core::ffi::c_int;
                                                                *E2_knum.offset(i as isize) = ((i
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_double
                                                                    * (d0 + 0.0001f64))
                                                                    as ::core::ffi::c_int
                                                                    - 1 as ::core::ffi::c_int;
                                                                if i == num_procs
                                                                    - 1 as ::core::ffi::c_int
                                                                {
                                                                    *E2_knum.offset(i as isize) = T2_knum
                                                                        - 1 as ::core::ffi::c_int;
                                                                }
                                                                if *E2_knum.offset(i as isize)
                                                                    < 0 as ::core::ffi::c_int
                                                                {
                                                                    *E2_knum.offset(i as isize) =
                                                                        0 as ::core::ffi::c_int;
                                                                }
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            numK = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_int>()
                                                    as size_t)
                                                    .wrapping_mul(num_procs as size_t),
                                            )
                                                as *mut ::core::ffi::c_int;
                                            'port_c_scope_11996: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < num_procs {
                                                    'port_c_scope_15032: {
                                                        *numK.offset(j as isize) = *E2_knum
                                                            .offset(j as isize)
                                                            - *S2_knum.offset(j as isize)
                                                            + 1 as ::core::ffi::c_int;
                                                        if *numK.offset(j as isize)
                                                            <= 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_15036: {
                                                                *numK.offset(j as isize) =
                                                                    0 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            Orb2MulP_CcDivision = malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(sizeMulP as size_t),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_11998: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < sizeMulP {
                                                    'port_c_scope_14902: {
                                                        let fresh18 = &raw mut *Orb2MulP_CcDivision
                                                            .offset(i as isize);
                                                        *fresh18 = malloc(
                                                            (::core::mem::size_of::<
                                                                *mut ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (ClaOrb_MAX[1
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut *mut ::core::ffi::c_double;
                                                        'port_c_scope_14904: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j
                                                                <= ClaOrb_MAX[1
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                            {
                                                                'port_c_scope_14908: {
                                                                    let fresh19 =
                                                                        &raw mut *(*Orb2MulP_CcDivision
                                                                            .offset(i as isize))
                                                                        .offset(j as isize);
                                                                    *fresh19 = malloc(
                                                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
                                                                            .wrapping_mul(*numK.offset(myrank as isize) as size_t),
                                                                    ) as *mut ::core::ffi::c_double;
                                                                    'port_c_scope_14910: {
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        while k
                                                                            < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                                * *numK.offset(myrank as isize)
                                                                        {
                                                                            *(*(*Orb2MulP_CcDivision.offset(i as isize))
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
                                                    i += 1;
                                                }
                                            }
                                            CGlobals::Nband[0 as ::core::ffi::c_int as usize] = l;
                                            if (l - CGlobals::l_min) % 2 as ::core::ffi::c_int
                                                == 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_14842: {
                                                    CGlobals::Nband
                                                        [1 as ::core::ffi::c_int as usize] =
                                                        l + 1 as ::core::ffi::c_int;
                                                }
                                            } else if (l - CGlobals::l_min)
                                                % 2 as ::core::ffi::c_int
                                                == 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_14845: {
                                                    CGlobals::Nband
                                                        [1 as ::core::ffi::c_int as usize] =
                                                        l - 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_14846: {
                                                    CGlobals::Nband
                                                        [1 as ::core::ffi::c_int as usize] =
                                                        0 as ::core::ffi::c_int;
                                                }
                                            }
                                            'port_c_scope_12001: {
                                                j = *S2_knum.offset(myrank as isize);
                                                while j <= *E2_knum.offset(myrank as isize) {
                                                    'port_c_scope_14480: {
                                                        CGlobals::Data_MulP = malloc(
                                                            (::core::mem::size_of::<
                                                                *mut *mut *mut ::core::ffi::c_double,
                                                            >() as size_t)
                                                                .wrapping_mul(4 as size_t),
                                                        ) as *mut *mut *mut *mut ::core::ffi::c_double;
                                                        'port_c_scope_14482: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < 4 as ::core::ffi::c_int {
                                                                'port_c_scope_14729: {
                                                                    let fresh20 =
                                                                        &raw mut *CGlobals::Data_MulP
                                                                            .offset(i as isize);
                                                                    *fresh20 = malloc(
                                                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                                                            as size_t)
                                                                            .wrapping_mul(1 as size_t),
                                                                    ) as *mut *mut *mut ::core::ffi::c_double;
                                                                    let fresh21 =
                                                                        &raw mut *(*CGlobals::Data_MulP
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                    *fresh21 = malloc(
                                                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                                            as size_t)
                                                                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                                                                    ) as *mut *mut ::core::ffi::c_double;
                                                                    'port_c_scope_14732: {
                                                                        j1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while j1
                                                                            <= CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_14736: {
                                                                                let fresh22 = &raw mut *(*(*CGlobals::Data_MulP.offset(i as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(j1 as isize);
                                                                                *fresh22 = malloc(
                                                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                        .wrapping_mul(
                                                                                            (TNO_MAX + 1 as ::core::ffi::c_int) as size_t,
                                                                                        ),
                                                                                ) as *mut ::core::ffi::c_double;
                                                                            }
                                                                            j1 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        EigenValue_Problem(
                                                            *(*k_xyz_Cc.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*k_xyz_Cc.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*k_xyz_Cc.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            1 as ::core::ffi::c_int,
                                                        );
                                                        'port_c_scope_14484: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < CGlobals::atomnum {
                                                                'port_c_scope_14563: {
                                                                    'port_c_scope_14564: {
                                                                        j2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while j2 < CGlobals::Spin_Dege + 1 as ::core::ffi::c_int {
                                                                            'port_c_scope_14568: {
                                                                                'port_c_scope_14569: {
                                                                                    j1 = 0 as ::core::ffi::c_int;
                                                                                    while j1 < 4 as ::core::ffi::c_int {
                                                                                        'port_c_scope_14573: {
                                                                                            'port_c_scope_14574: {
                                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                                while i1
                                                                                                    < *CGlobals::Total_NumOrbs
                                                                                                        .offset((i + 1 as ::core::ffi::c_int) as isize)
                                                                                                {
                                                                                                    'port_c_scope_14578: {
                                                                                                        if CGlobals::Nband[j2 as usize] == l {
                                                                                                            'port_c_scope_14581: {
                                                                                                                *(*(*Orb2MulP_CcDivision
                                                                                                                    .offset((j1 + j2 * 4 as ::core::ffi::c_int) as isize))
                                                                                                                    .offset(
                                                                                                                        *(*ClaOrb.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                                                            .offset(i1 as isize) as isize,
                                                                                                                    ))
                                                                                                                    .offset(
                                                                                                                        ((j - *S2_knum.offset(myrank as isize))
                                                                                                                            * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                                    )
                                                                                                                    += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                                                        .offset(i1 as isize);
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                    i1 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        j1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            j2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        'port_c_scope_14485: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < 4 as ::core::ffi::c_int {
                                                                'port_c_scope_14496: {
                                                                    'port_c_scope_14497: {
                                                                        j1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while j1
                                                                            <= CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_14526: {
                                                                                free(
                                                                                    *(*(*CGlobals::Data_MulP.offset(i as isize))
                                                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(j1 as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            j1 += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*CGlobals::Data_MulP.offset(i as isize))
                                                                            .offset(0 as ::core::ffi::c_int as isize)
                                                                            as *mut ::core::ffi::c_void,
                                                                    );
                                                                    free(
                                                                        *CGlobals::Data_MulP.offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            CGlobals::Data_MulP
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            MPI_Barrier(MPI_COMM_WORLD);
                                            Orb2MulP_Cc = malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(sizeMulP as size_t),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_12004: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < sizeMulP {
                                                    'port_c_scope_14328: {
                                                        let fresh23 = &raw mut *Orb2MulP_Cc
                                                            .offset(i as isize);
                                                        *fresh23 = malloc(
                                                            (::core::mem::size_of::<
                                                                *mut ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (ClaOrb_MAX[1
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut *mut ::core::ffi::c_double;
                                                        if myrank == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_14332: {
                                                                'port_c_scope_14333: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        <= ClaOrb_MAX[1
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                    {
                                                                        'port_c_scope_14337: {
                                                                            let fresh24 =
                                                                                &raw mut *(*Orb2MulP_Cc
                                                                                    .offset(
                                                                                        i as isize,
                                                                                    ))
                                                                                .offset(j as isize);
                                                                            *fresh24 = malloc(
                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
                                                                                    .wrapping_mul(
                                                                                        (count_Pair3M * 2 as ::core::ffi::c_int
                                                                                            + 1 as ::core::ffi::c_int) as size_t,
                                                                                    ),
                                                                            ) as *mut ::core::ffi::c_double;
                                                                            'port_c_scope_14339: {
                                                                                k = 0 as ::core::ffi::c_int;
                                                                                while k
                                                                                    < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                                        * (count_Pair3M * 2 as ::core::ffi::c_int
                                                                                            + 1 as ::core::ffi::c_int)
                                                                                {
                                                                                    'port_c_scope_14343: {
                                                                                        *(*(*Orb2MulP_Cc.offset(i as isize)).offset(j as isize))
                                                                                            .offset(k as isize) = 0.0f64;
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
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            recvCount = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_int>()
                                                    as size_t)
                                                    .wrapping_mul(num_procs as size_t),
                                            )
                                                as *mut ::core::ffi::c_int;
                                            displs = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_int>()
                                                    as size_t)
                                                    .wrapping_mul(num_procs as size_t),
                                            )
                                                as *mut ::core::ffi::c_int;
                                            i2 = (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                * *numK.offset(myrank as isize);
                                            'port_c_scope_12008: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < num_procs {
                                                    'port_c_scope_14240: {
                                                        *recvCount.offset(j as isize) =
                                                            (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                * *numK.offset(j as isize);
                                                        *displs.offset(j as isize) = *S2_knum
                                                            .offset(j as isize)
                                                            * (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int);
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            free(numK as *mut ::core::ffi::c_void);
                                            'port_c_scope_12010: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1 < sizeMulP {
                                                    'port_c_scope_14143: {
                                                        'port_c_scope_14144: {
                                                            i1 = 0 as ::core::ffi::c_int;
                                                            while i1
                                                                <= ClaOrb_MAX[1
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                            {
                                                                'port_c_scope_14148: {
                                                                    MPI_Gatherv(
                                                                        *(*Orb2MulP_CcDivision.offset(j1 as isize))
                                                                            .offset(i1 as isize) as *const ::core::ffi::c_void,
                                                                        i2,
                                                                        MPI_DOUBLE,
                                                                        *(*Orb2MulP_Cc.offset(j1 as isize)).offset(i1 as isize)
                                                                            as *mut ::core::ffi::c_void,
                                                                        recvCount as *const ::core::ffi::c_int,
                                                                        displs as *const ::core::ffi::c_int,
                                                                        MPI_DOUBLE,
                                                                        0 as ::core::ffi::c_int,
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
                                            free(recvCount as *mut ::core::ffi::c_void);
                                            free(displs as *mut ::core::ffi::c_void);
                                            hit_Total[0 as ::core::ffi::c_int as usize] += i_Cc;
                                            if myrank == 0 as ::core::ffi::c_int {
                                                'port_c_scope_13438: {
                                                    strcpy(
                                                        &raw mut fname_MP
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut CGlobals::fname_out
                                                            as *mut ::core::ffi::c_char,
                                                    );
                                                    strcat(
                                                        &raw mut fname_MP
                                                            as *mut ::core::ffi::c_char,
                                                        b".AtomMulP\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    fp1 = fopen(
                                                        &raw mut fname_MP
                                                            as *mut ::core::ffi::c_char,
                                                        b"a\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    )
                                                        as *mut FILE;
                                                    'port_c_scope_13442: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < i_Cc {
                                                            'port_c_scope_13943: {
                                                                Print_kxyzEig(
                                                                    &raw mut Pdata_s
                                                                        as *mut ::core::ffi::c_char,
                                                                    *(*k_xyz_Cc.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize),
                                                                    *(*k_xyz_Cc.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize),
                                                                    *(*k_xyz_Cc.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize),
                                                                    l,
                                                                    *EIG_Cc.offset(j as isize),
                                                                );
                                                                fprintf(
                                                                    fp1,
                                                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                );
                                                                'port_c_scope_13946: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::atomnum {
                                                                        'port_c_scope_13958: {
                                                                            'port_c_scope_13959: {
                                                                                j1 = 0 as ::core::ffi::c_int;
                                                                                while j1 < 4 as ::core::ffi::c_int {
                                                                                    'port_c_scope_13963: {
                                                                                        let mut tempMulP_Cc: ::core::ffi::c_double = 0.0f64;
                                                                                        'port_c_scope_13965: {
                                                                                            i2 = 0 as ::core::ffi::c_int;
                                                                                            while i2 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                                                                                'port_c_scope_13981: {
                                                                                                    tempMulP_Cc
                                                                                                        += *(*(*Orb2MulP_Cc.offset(j1 as isize))
                                                                                                            .offset(i2 as isize))
                                                                                                            .offset(
                                                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                            );
                                                                                                }
                                                                                                i2 += 1;
                                                                                            }
                                                                                        }
                                                                                        fprintf(
                                                                                            fp1,
                                                                                            b"%20.16f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                            tempMulP_Cc,
                                                                                        );
                                                                                    }
                                                                                    j1 += 1;
                                                                                }
                                                                            }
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
                                                    'port_c_scope_13444: {
                                                        i1 = 0 as ::core::ffi::c_int;
                                                        while i1
                                                            <= ClaOrb_MAX
                                                                [0 as ::core::ffi::c_int as usize]
                                                        {
                                                            'port_c_scope_13701: {
                                                                strcpy(
                                                                    &raw mut fname_MP
                                                                        as *mut ::core::ffi::c_char,
                                                                    &raw mut CGlobals::fname_out
                                                                        as *mut ::core::ffi::c_char,
                                                                );
                                                                strcat(
                                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                    b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                                strcat(
                                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                    &raw mut *(&raw mut OrbSym
                                                                        as *mut [::core::ffi::c_char; 2])
                                                                        .offset(i1 as isize) as *mut ::core::ffi::c_char,
                                                                );
                                                                fp1 = fopen(
                                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                                                ) as *mut FILE;
                                                                'port_c_scope_13706: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < i_Cc {
                                                                        'port_c_scope_13716: {
                                                                            Print_kxyzEig(
                                                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(j as isize),
                                                                                *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(j as isize),
                                                                                *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(j as isize),
                                                                                l,
                                                                                *EIG_Cc.offset(j as isize),
                                                                            );
                                                                            fprintf(
                                                                                fp1,
                                                                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                            );
                                                                            'port_c_scope_13719: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::atomnum {
                                                                                    'port_c_scope_13731: {
                                                                                        'port_c_scope_13732: {
                                                                                            j1 = 0 as ::core::ffi::c_int;
                                                                                            while j1 < 4 as ::core::ffi::c_int {
                                                                                                'port_c_scope_13736: {
                                                                                                    let mut tempMulP_Cc: ::core::ffi::c_double = 0.0f64;
                                                                                                    'port_c_scope_13738: {
                                                                                                        i2 = 0 as ::core::ffi::c_int;
                                                                                                        while i2 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                                                                                            'port_c_scope_13754: {
                                                                                                                if OrbSym[i1 as usize][0 as ::core::ffi::c_int as usize]
                                                                                                                    as ::core::ffi::c_int
                                                                                                                    == *(*OrbName.offset(i2 as isize))
                                                                                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                        as ::core::ffi::c_int
                                                                                                                {
                                                                                                                    'port_c_scope_13757: {
                                                                                                                        tempMulP_Cc
                                                                                                                            += *(*(*Orb2MulP_Cc.offset(j1 as isize))
                                                                                                                                .offset(i2 as isize))
                                                                                                                                .offset(
                                                                                                                                    (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                                                );
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i2 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    fprintf(
                                                                                                        fp1,
                                                                                                        b"%20.16f \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                        tempMulP_Cc,
                                                                                                    );
                                                                                                }
                                                                                                j1 += 1;
                                                                                            }
                                                                                        }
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
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                    'port_c_scope_13445: {
                                                        i1 = 1 as ::core::ffi::c_int;
                                                        while i1
                                                            <= ClaOrb_MAX
                                                                [1 as ::core::ffi::c_int as usize]
                                                        {
                                                            'port_c_scope_13449: {
                                                                strcpy(
                                                                    &raw mut fname_MP
                                                                        as *mut ::core::ffi::c_char,
                                                                    &raw mut CGlobals::fname_out
                                                                        as *mut ::core::ffi::c_char,
                                                                );
                                                                strcat(
                                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                    b".MulP_\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                                strcat(
                                                                    &raw mut fname_MP
                                                                        as *mut ::core::ffi::c_char,
                                                                    *OrbName.offset(i1 as isize),
                                                                );
                                                                fp1 = fopen(
                                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                                                ) as *mut FILE;
                                                                'port_c_scope_13454: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < i_Cc {
                                                                        'port_c_scope_13464: {
                                                                            Print_kxyzEig(
                                                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(j as isize),
                                                                                *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(j as isize),
                                                                                *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(j as isize),
                                                                                l,
                                                                                *EIG_Cc.offset(j as isize),
                                                                            );
                                                                            fprintf(
                                                                                fp1,
                                                                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                            );
                                                                            'port_c_scope_13467: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < CGlobals::atomnum {
                                                                                    'port_c_scope_13479: {
                                                                                        fprintf(
                                                                                            fp1,
                                                                                            b"%20.16f %20.16f \0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            *(*(*Orb2MulP_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(
                                                                                                    (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                ),
                                                                                            *(*(*Orb2MulP_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(
                                                                                                    (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                ),
                                                                                        );
                                                                                        fprintf(
                                                                                            fp1,
                                                                                            b"%20.16f %20.16f \0" as *const u8
                                                                                                as *const ::core::ffi::c_char,
                                                                                            *(*(*Orb2MulP_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(
                                                                                                    (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                ),
                                                                                            *(*(*Orb2MulP_Cc.offset(3 as ::core::ffi::c_int as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(
                                                                                                    (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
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
                                                            }
                                                            i1 += 1;
                                                        }
                                                    }
                                                }
                                            }
                                            if CGlobals::Spin_Dege == 1 as ::core::ffi::c_int
                                                && CGlobals::Nband[0 as ::core::ffi::c_int as usize]
                                                    < CGlobals::Nband
                                                        [1 as ::core::ffi::c_int as usize]
                                            {
                                                'port_c_scope_12589: {
                                                    hit_Total[1 as ::core::ffi::c_int as usize] +=
                                                        i_Cc * 2 as ::core::ffi::c_int;
                                                    if myrank == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_12593: {
                                                            strcpy(
                                                                &raw mut fname_MP
                                                                    as *mut ::core::ffi::c_char,
                                                                &raw mut CGlobals::fname_out
                                                                    as *mut ::core::ffi::c_char,
                                                            );
                                                            strcat(
                                                                &raw mut fname_MP
                                                                    as *mut ::core::ffi::c_char,
                                                                b".AtomMulP\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                            strcat(
                                                                &raw mut fname_MP
                                                                    as *mut ::core::ffi::c_char,
                                                                b"_Dege\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            );
                                                            fp1 = fopen(
                                                                &raw mut fname_MP
                                                                    as *mut ::core::ffi::c_char,
                                                                b"a\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                            )
                                                                as *mut FILE;
                                                            'port_c_scope_12598: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < i_Cc {
                                                                    'port_c_scope_13228: {
                                                                        Print_kxyzEig(
                                                                            &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                            *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(j as isize),
                                                                            *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(j as isize),
                                                                            *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(j as isize),
                                                                            l,
                                                                            *EIG_Cc.offset(j as isize),
                                                                        );
                                                                        fprintf(
                                                                            fp1,
                                                                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                            &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                        );
                                                                        'port_c_scope_13231: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i
                                                                                < CGlobals::atomnum
                                                                            {
                                                                                'port_c_scope_13243: {
                                                                                    'port_c_scope_13244: {
                                                                                        j1 = 0 as ::core::ffi::c_int;
                                                                                        while j1 < 8 as ::core::ffi::c_int {
                                                                                            'port_c_scope_13248: {
                                                                                                let mut tempMulP_Cc: ::core::ffi::c_double = 0.0f64;
                                                                                                'port_c_scope_13250: {
                                                                                                    i2 = 0 as ::core::ffi::c_int;
                                                                                                    while i2 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                                                                                        'port_c_scope_13266: {
                                                                                                            tempMulP_Cc
                                                                                                                += *(*(*Orb2MulP_Cc.offset(j1 as isize))
                                                                                                                    .offset(i2 as isize))
                                                                                                                    .offset(
                                                                                                                        (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                                    );
                                                                                                        }
                                                                                                        i2 += 1;
                                                                                                    }
                                                                                                }
                                                                                                fprintf(
                                                                                                    fp1,
                                                                                                    b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    tempMulP_Cc,
                                                                                                );
                                                                                            }
                                                                                            j1 += 1;
                                                                                        }
                                                                                    }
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
                                                            'port_c_scope_12600: {
                                                                i1 = 0 as ::core::ffi::c_int;
                                                                while i1
                                                                    <= ClaOrb_MAX[0
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                {
                                                                    'port_c_scope_12978: {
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
                                                                            &raw mut *(&raw mut OrbSym
                                                                                as *mut [::core::ffi::c_char; 2])
                                                                                .offset(i1 as isize) as *mut ::core::ffi::c_char,
                                                                        );
                                                                        strcat(
                                                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                            b"_Dege\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                        fp1 = fopen(
                                                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        ) as *mut FILE;
                                                                        'port_c_scope_12984: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < i_Cc {
                                                                                'port_c_scope_12994: {
                                                                                    Print_kxyzEig(
                                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                        *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize),
                                                                                        *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize),
                                                                                        *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize),
                                                                                        l,
                                                                                        *EIG_Cc.offset(j as isize),
                                                                                    );
                                                                                    fprintf(
                                                                                        fp1,
                                                                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                    );
                                                                                    'port_c_scope_12997: {
                                                                                        i = 0 as ::core::ffi::c_int;
                                                                                        while i < CGlobals::atomnum {
                                                                                            'port_c_scope_13009: {
                                                                                                'port_c_scope_13010: {
                                                                                                    j1 = 0 as ::core::ffi::c_int;
                                                                                                    while j1 < 8 as ::core::ffi::c_int {
                                                                                                        'port_c_scope_13014: {
                                                                                                            let mut tempMulP_Cc: ::core::ffi::c_double = 0.0f64;
                                                                                                            'port_c_scope_13016: {
                                                                                                                i2 = 0 as ::core::ffi::c_int;
                                                                                                                while i2 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                                                                                                    'port_c_scope_13032: {
                                                                                                                        if OrbSym[i1 as usize][0 as ::core::ffi::c_int as usize]
                                                                                                                            as ::core::ffi::c_int
                                                                                                                            == *(*OrbName.offset(i2 as isize))
                                                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                                                as ::core::ffi::c_int
                                                                                                                        {
                                                                                                                            'port_c_scope_13035: {
                                                                                                                                tempMulP_Cc
                                                                                                                                    += *(*(*Orb2MulP_Cc.offset(j1 as isize))
                                                                                                                                        .offset(i2 as isize))
                                                                                                                                        .offset(
                                                                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                                                        );
                                                                                                                            }
                                                                                                                        }
                                                                                                                    }
                                                                                                                    i2 += 1;
                                                                                                                }
                                                                                                            }
                                                                                                            fprintf(
                                                                                                                fp1,
                                                                                                                b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                                tempMulP_Cc,
                                                                                                            );
                                                                                                        }
                                                                                                        j1 += 1;
                                                                                                    }
                                                                                                }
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
                                                                    }
                                                                    i1 += 1;
                                                                }
                                                            }
                                                            'port_c_scope_12601: {
                                                                i1 = 1 as ::core::ffi::c_int;
                                                                while i1
                                                                    <= ClaOrb_MAX[1
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                {
                                                                    'port_c_scope_12605: {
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
                                                                            *OrbName.offset(i1 as isize),
                                                                        );
                                                                        strcat(
                                                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                            b"_Dege\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        );
                                                                        fp1 = fopen(
                                                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        ) as *mut FILE;
                                                                        'port_c_scope_12611: {
                                                                            j = 0 as ::core::ffi::c_int;
                                                                            while j < i_Cc {
                                                                                'port_c_scope_12621: {
                                                                                    Print_kxyzEig(
                                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                        *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize),
                                                                                        *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize),
                                                                                        *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize),
                                                                                        l,
                                                                                        *EIG_Cc.offset(j as isize),
                                                                                    );
                                                                                    fprintf(
                                                                                        fp1,
                                                                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                                    );
                                                                                    'port_c_scope_12624: {
                                                                                        i = 0 as ::core::ffi::c_int;
                                                                                        while i < CGlobals::atomnum {
                                                                                            'port_c_scope_12636: {
                                                                                                fprintf(
                                                                                                    fp1,
                                                                                                    b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    *(*(*Orb2MulP_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(
                                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                        )
                                                                                                        + *(*(*Orb2MulP_Cc.offset(4 as ::core::ffi::c_int as isize))
                                                                                                            .offset(i1 as isize))
                                                                                                            .offset(
                                                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                            ),
                                                                                                );
                                                                                                fprintf(
                                                                                                    fp1,
                                                                                                    b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    *(*(*Orb2MulP_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(
                                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                        )
                                                                                                        + *(*(*Orb2MulP_Cc.offset(5 as ::core::ffi::c_int as isize))
                                                                                                            .offset(i1 as isize))
                                                                                                            .offset(
                                                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                            ),
                                                                                                );
                                                                                                fprintf(
                                                                                                    fp1,
                                                                                                    b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    *(*(*Orb2MulP_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(
                                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                        )
                                                                                                        + *(*(*Orb2MulP_Cc.offset(6 as ::core::ffi::c_int as isize))
                                                                                                            .offset(i1 as isize))
                                                                                                            .offset(
                                                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                            ),
                                                                                                );
                                                                                                fprintf(
                                                                                                    fp1,
                                                                                                    b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                                    *(*(*Orb2MulP_Cc.offset(3 as ::core::ffi::c_int as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(
                                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                        )
                                                                                                        + *(*(*Orb2MulP_Cc.offset(7 as ::core::ffi::c_int as isize))
                                                                                                            .offset(i1 as isize))
                                                                                                            .offset(
                                                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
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
                                                                    }
                                                                    i1 += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            if myrank == 0 as ::core::ffi::c_int {
                                                'port_c_scope_12156: {
                                                    strcpy(
                                                        &raw mut fname_Spin
                                                            as *mut ::core::ffi::c_char,
                                                        &raw mut CGlobals::fname_out
                                                            as *mut ::core::ffi::c_char,
                                                    );
                                                    name_Nband(
                                                        &raw mut fname_Spin
                                                            as *mut ::core::ffi::c_char,
                                                        b".Pxyz_\0" as *const u8
                                                            as *const ::core::ffi::c_char
                                                            as *mut ::core::ffi::c_char,
                                                        l,
                                                    );
                                                    fp1 = fopen(
                                                        &raw mut fname_Spin
                                                            as *mut ::core::ffi::c_char,
                                                        b"a\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    )
                                                        as *mut FILE;
                                                    'port_c_scope_12160: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < i_Cc {
                                                            'port_c_scope_12170: {
                                                                'port_c_scope_12171: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < 3
                                                                        as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_12463: {
                                                                            fprintf(
                                                                                fp1,
                                                                                b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                                CGlobals::rtv[1 as ::core::ffi::c_int
                                                                                    as usize][(i + 1 as ::core::ffi::c_int) as usize]
                                                                                    * *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(j as isize)
                                                                                    + CGlobals::rtv[2 as ::core::ffi::c_int
                                                                                        as usize][(i + 1 as ::core::ffi::c_int) as usize]
                                                                                        * *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize)
                                                                                    + CGlobals::rtv[3 as ::core::ffi::c_int
                                                                                        as usize][(i + 1 as ::core::ffi::c_int) as usize]
                                                                                        * *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                                            .offset(j as isize),
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                Re11 = 0 as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                                Re22 = 0 as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                                Re12 = 0 as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                                Im12 = 0 as ::core::ffi::c_int
                                                                    as ::core::ffi::c_double;
                                                                'port_c_scope_12176: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < CGlobals::atomnum {
                                                                        'port_c_scope_12339: {
                                                                            let mut tempMulP_Cc: [::core::ffi::c_double; 4] = [
                                                                                0.0f64,
                                                                                0.,
                                                                                0.,
                                                                                0.,
                                                                            ];
                                                                            'port_c_scope_12341: {
                                                                                j1 = 0 as ::core::ffi::c_int;
                                                                                while j1 < 4 as ::core::ffi::c_int {
                                                                                    'port_c_scope_12381: {
                                                                                        'port_c_scope_12382: {
                                                                                            i2 = 0 as ::core::ffi::c_int;
                                                                                            while i2 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                                                                                'port_c_scope_12386: {
                                                                                                    tempMulP_Cc[j1 as usize]
                                                                                                        += *(*(*Orb2MulP_Cc.offset(j1 as isize))
                                                                                                            .offset(i2 as isize))
                                                                                                            .offset(
                                                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                                            );
                                                                                                }
                                                                                                i2 += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    j1 += 1;
                                                                                }
                                                                            }
                                                                            Re11 += tempMulP_Cc[0 as ::core::ffi::c_int as usize];
                                                                            Re22 += tempMulP_Cc[1 as ::core::ffi::c_int as usize];
                                                                            Re12 += tempMulP_Cc[2 as ::core::ffi::c_int as usize];
                                                                            Im12 += tempMulP_Cc[3 as ::core::ffi::c_int as usize];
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
                                            'port_c_scope_12017: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < sizeMulP {
                                                    'port_c_scope_12104: {
                                                        'port_c_scope_12105: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j
                                                                <= ClaOrb_MAX[1
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                            {
                                                                'port_c_scope_12120: {
                                                                    free(
                                                                        *(*Orb2MulP_CcDivision.offset(i as isize))
                                                                            .offset(j as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                        free(
                                                            *Orb2MulP_CcDivision.offset(i as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            free(Orb2MulP_CcDivision as *mut ::core::ffi::c_void);
                                            'port_c_scope_12019: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < sizeMulP {
                                                    'port_c_scope_12031: {
                                                        'port_c_scope_12032: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j
                                                                <= ClaOrb_MAX[1
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                            {
                                                                'port_c_scope_12047: {
                                                                    if myrank
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_12050: {
                                                                            free(
                                                                                *(*Orb2MulP_Cc.offset(i as isize)).offset(j as isize)
                                                                                    as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                j += 1;
                                                            }
                                                        }
                                                        free(*Orb2MulP_Cc.offset(i as isize)
                                                            as *mut ::core::ffi::c_void);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            free(Orb2MulP_Cc as *mut ::core::ffi::c_void);
                                        }
                                    }
                                    free(trace_Cc as *mut ::core::ffi::c_void);
                                    'port_c_scope_11669: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 3 as ::core::ffi::c_int {
                                            'port_c_scope_11965: {
                                                free(*k_xyz_Cc.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(k_xyz_Cc as *mut ::core::ffi::c_void);
                                    free(EIG_Cc as *mut ::core::ffi::c_void);
                                    'port_c_scope_11672: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 4 as ::core::ffi::c_int {
                                            'port_c_scope_11901: {
                                                'port_c_scope_11902: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= count_hitD {
                                                        'port_c_scope_11917: {
                                                            free(
                                                                *(*frame_hit3M.offset(i as isize))
                                                                    .offset(j as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                free(*frame_hit3M.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(frame_hit3M as *mut ::core::ffi::c_void);
                                    'port_c_scope_11674: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 4 as ::core::ffi::c_int {
                                            'port_c_scope_11811: {
                                                'port_c_scope_11812: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < 3 as ::core::ffi::c_int {
                                                        'port_c_scope_11827: {
                                                            'port_c_scope_11828: {
                                                                i2 = 0 as ::core::ffi::c_int;
                                                                while i2 <= count_hitD {
                                                                    'port_c_scope_11847: {
                                                                        free(
                                                                            *(*(*k_xyz_frame3M.offset(i as isize)).offset(j as isize))
                                                                                .offset(i2 as isize) as *mut ::core::ffi::c_void,
                                                                        );
                                                                    }
                                                                    i2 += 1;
                                                                }
                                                            }
                                                            free(
                                                                *(*k_xyz_frame3M.offset(i as isize))
                                                                    .offset(j as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                free(*k_xyz_frame3M.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(k_xyz_frame3M as *mut ::core::ffi::c_void);
                                    'port_c_scope_11676: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < 4 as ::core::ffi::c_int {
                                            'port_c_scope_11752: {
                                                'port_c_scope_11753: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= count_hitD {
                                                        'port_c_scope_11768: {
                                                            free(
                                                                *(*EIG_frame3M.offset(i as isize))
                                                                    .offset(j as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                free(*EIG_frame3M.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(EIG_frame3M as *mut ::core::ffi::c_void);
                                    free(count_hit3M as *mut ::core::ffi::c_void);
                                    'port_c_scope_11679: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i <= count_T_hit3M {
                                            'port_c_scope_11714: {
                                                free(*pair_hit3M.offset(i as isize)
                                                    as *mut ::core::ffi::c_void);
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(pair_hit3M as *mut ::core::ffi::c_void);
                                    dtime(&raw mut Etime);
                                    *Time_MulP.offset((l - CGlobals::l_min) as isize) +=
                                        Etime - Stime;
                                }
                                l += 1;
                            }
                        }
                    }
                    i_height += 1;
                }
            }
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_11273: {
                    PRINTFF!(
                        b"Total MulP data:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        hit_Total[0 as ::core::ffi::c_int as usize],
                    );
                    PRINTFF!(
                        b"###########################################\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_11276: {
                        j2 = 0 as ::core::ffi::c_int;
                        while j2 <= CGlobals::Spin_Dege {
                            'port_c_scope_11280: {
                                strcpy(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b".AtomMulP\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                if j2 == 1 as ::core::ffi::c_int {
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b"_Dege\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                                fp1 = fopen(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                                fprintf(
                                    fp1,
                                    b"%6d %4d\0" as *const u8 as *const ::core::ffi::c_char,
                                    hit_Total[j2 as usize],
                                    CGlobals::atomnum,
                                );
                                fclose(fp1);
                                'port_c_scope_11288: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_11406: {
                                            strcpy(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b".MulP_\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut *(&raw mut OrbSym
                                                    as *mut [::core::ffi::c_char; 2])
                                                    .offset(i1 as isize)
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            if j2 == 1 as ::core::ffi::c_int {
                                                strcat(
                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                    b"_Dege\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            fp1 = fopen(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                                            fprintf(
                                                fp1,
                                                b"%6d %4d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                hit_Total[j2 as usize],
                                                CGlobals::atomnum,
                                            );
                                            fclose(fp1);
                                        }
                                        i1 += 1;
                                    }
                                }
                                'port_c_scope_11289: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_11293: {
                                            strcpy(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b".MulP_\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                *OrbName.offset(i1 as isize),
                                            );
                                            if j2 == 1 as ::core::ffi::c_int {
                                                strcat(
                                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                    b"_Dege\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                            fp1 = fopen(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                                            fprintf(
                                                fp1,
                                                b"%6d %4d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                hit_Total[j2 as usize],
                                                CGlobals::atomnum,
                                            );
                                            fclose(fp1);
                                        }
                                        i1 += 1;
                                    }
                                }
                            }
                            j2 += 1;
                        }
                    }
                }
            }
            'port_c_scope_10997: {
                i = 0 as ::core::ffi::c_int;
                while i <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_11248: {
                        free(*OrbName.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(OrbName as *mut ::core::ffi::c_void);
            'port_c_scope_10999: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_11219: {
                        free(*k_xyz.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(k_xyz as *mut ::core::ffi::c_void);
            free(CGlobals::EIGEN as *mut ::core::ffi::c_void);
            free(EIGEN_MP as *mut ::core::ffi::c_void);
            'port_c_scope_11003: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_11177: {
                        free(*k_index_hitD.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(k_index_hitD as *mut ::core::ffi::c_void);
            'port_c_scope_11005: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_11148: {
                        free(*k_xyz_domain.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(k_xyz_domain as *mut ::core::ffi::c_void);
            free(EIGEN_domain as *mut ::core::ffi::c_void);
            if myrank == 0 as ::core::ffi::c_int {
                PRINTFF!(
                    b"###########################################\n\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            'port_c_scope_11009: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11091: {
                        free(*An2Spe.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(An2Spe as *mut ::core::ffi::c_void);
            'port_c_scope_11011: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11060: {
                        free(*ClaOrb.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(ClaOrb as *mut ::core::ffi::c_void);
            free(S_knum as *mut ::core::ffi::c_void);
            free(E_knum as *mut ::core::ffi::c_void);
            free(S2_knum as *mut ::core::ffi::c_void);
            free(E2_knum as *mut ::core::ffi::c_void);
            #[cfg(not(SIGMAEK))]
            {
                free_scfout();
            }
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_10771: {
            PRINTFF!(
                b"############ CALC TIME ####################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            dtime(&raw mut TEtime);
            PRINTFF!(
                b"  Total Calculation Time:%10.6lf (s)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                TEtime - TStime,
            );
            if fo_inp == 1 as ::core::ffi::c_int && fo_wf == 1 as ::core::ffi::c_int {
                'port_c_scope_10796: {
                    PRINTFF!(
                        b"        Eigen Value Calc:%10.6lf (s)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        Time_EIG,
                    );
                    'port_c_scope_10798: {
                        l = CGlobals::l_min;
                        while l <= CGlobals::l_max {
                            'port_c_scope_10802: {
                                PRINTFF!(
                                    b" l=%4d:    Contour Calc:%10.6lf (s)\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    l,
                                    *Time_Contour.offset((l - CGlobals::l_min) as isize),
                                );
                                PRINTFF!(
                                    b"               MulP Calc:%10.6lf (s)\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *Time_MulP.offset((l - CGlobals::l_min) as isize),
                                );
                            }
                            l += 1;
                        }
                    }
                }
            }
            PRINTFF!(
                b"###########################################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if fo_inp == 1 as ::core::ffi::c_int && fo_wf == 1 as ::core::ffi::c_int {
        'port_c_scope_10738: {
            free(Time_Contour as *mut ::core::ffi::c_void);
            free(Time_MulP as *mut ::core::ffi::c_void);
        }
    }
    #[cfg(not(SIGMAEK))]
    {
        MPI_Finalize();
    }
    return 0 as ::core::ffi::c_int;
}
}
#[cfg(not(SIGMAEK))]
#[no_mangle]
pub unsafe extern "C" fn func_Newton(
    mut k1: *mut ::core::ffi::c_double,
    mut E1: ::core::ffi::c_double,
    mut k2: *mut ::core::ffi::c_double,
    mut E2: ::core::ffi::c_double,
    mut k3: *mut ::core::ffi::c_double,
    mut E3: *mut ::core::ffi::c_double,
    mut EF: ::core::ffi::c_double,
    mut l: ::core::ffi::c_int,
    mut loopMAX: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    if loopMAX < 1 as ::core::ffi::c_int {
        loopMAX = 1 as ::core::ffi::c_int;
    }
    'port_c_scope_8736: {
        i = 0 as ::core::ffi::c_int;
        while i < loopMAX {
            d0 = (E2 * *k1.offset(0 as ::core::ffi::c_int as isize)
                - E1 * *k2.offset(0 as ::core::ffi::c_int as isize))
                / (E2 - E1);
            if d0 < *k1.offset(0 as ::core::ffi::c_int as isize)
                && d0 < *k2.offset(0 as ::core::ffi::c_int as isize)
                || d0 > *k1.offset(0 as ::core::ffi::c_int as isize)
                    && d0 > *k2.offset(0 as ::core::ffi::c_int as isize)
            {
                d0 = (*k1.offset(0 as ::core::ffi::c_int as isize)
                    + *k2.offset(0 as ::core::ffi::c_int as isize))
                    * 0.5f64;
            }
            d1 = (E2 * *k1.offset(1 as ::core::ffi::c_int as isize)
                - E1 * *k2.offset(1 as ::core::ffi::c_int as isize))
                / (E2 - E1);
            if d1 < *k1.offset(1 as ::core::ffi::c_int as isize)
                && d1 < *k2.offset(1 as ::core::ffi::c_int as isize)
                || d1 > *k1.offset(1 as ::core::ffi::c_int as isize)
                    && d1 > *k2.offset(1 as ::core::ffi::c_int as isize)
            {
                d1 = (*k1.offset(1 as ::core::ffi::c_int as isize)
                    + *k2.offset(1 as ::core::ffi::c_int as isize))
                    * 0.5f64;
            }
            d2 = (E2 * *k1.offset(2 as ::core::ffi::c_int as isize)
                - E1 * *k2.offset(2 as ::core::ffi::c_int as isize))
                / (E2 - E1);
            if d2 < *k1.offset(2 as ::core::ffi::c_int as isize)
                && d2 < *k2.offset(2 as ::core::ffi::c_int as isize)
                || d2 > *k1.offset(2 as ::core::ffi::c_int as isize)
                    && d2 > *k2.offset(2 as ::core::ffi::c_int as isize)
            {
                d2 = (*k1.offset(2 as ::core::ffi::c_int as isize)
                    + *k2.offset(2 as ::core::ffi::c_int as isize))
                    * 0.5f64;
            }
            if CGlobals::switch_Eigen_Newton == 1 as ::core::ffi::c_int {
                'port_c_scope_8893: {
                    d3 = E1 + E2;
                    if d3 < E1 && d3 < E2 || d3 > E1 && d3 > E2 {
                        d3 = (E1 + E2) * 0.5f64;
                    }
                }
            } else if CGlobals::switch_Eigen_Newton == 0 as ::core::ffi::c_int {
                'port_c_scope_8896: {
                    EigenValue_Problem(d0, d1, d2, 0 as ::core::ffi::c_int);
                    d3 = *CGlobals::EIGEN.offset(l as isize);
                }
            }
            if (d3 - EF) * (E1 - EF) < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_8800: {
                    *k2.offset(0 as ::core::ffi::c_int as isize) = d0;
                    *k2.offset(1 as ::core::ffi::c_int as isize) = d1;
                    *k2.offset(2 as ::core::ffi::c_int as isize) = d2;
                    E2 = d3;
                }
            } else if (d3 - EF) * (E2 - EF) < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_8803: {
                    *k1.offset(0 as ::core::ffi::c_int as isize) = d0;
                    *k1.offset(1 as ::core::ffi::c_int as isize) = d1;
                    *k1.offset(2 as ::core::ffi::c_int as isize) = d2;
                    E1 = d3;
                }
            }
            if fabs(d3 - EF) <= 1.0e-5f64 {
                break;
            }
            i += 1;
        }
    }
    *k3.offset(0 as ::core::ffi::c_int as isize) = d0;
    *k3.offset(1 as ::core::ffi::c_int as isize) = d1;
    *k3.offset(2 as ::core::ffi::c_int as isize) = d2;
    *E3.offset(0 as ::core::ffi::c_int as isize) = d3;
}
#[no_mangle]
pub unsafe extern "C" fn scaleVector(
    mut v: *mut ::core::ffi::c_double,
    mut v1: *mut ::core::ffi::c_double,
    mut v2: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    return (*v - *v1) / (*v2 - *v1);
}
#[no_mangle]
pub unsafe extern "C" fn vectorize(
    mut scale: ::core::ffi::c_double,
    mut v1: *mut ::core::ffi::c_double,
    mut v2: *mut ::core::ffi::c_double,
    mut v: *mut ::core::ffi::c_double,
    mut n: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_10055: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_10059: {
                *v.offset(i as isize) =
                    (1.0f64 - scale) * *v1.offset(i as isize) + scale * *v2.offset(i as isize);
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn func_Brent(
    mut k1: *mut ::core::ffi::c_double,
    mut E1: ::core::ffi::c_double,
    mut k2: *mut ::core::ffi::c_double,
    mut E2: ::core::ffi::c_double,
    mut k3: *mut ::core::ffi::c_double,
    mut E3: *mut ::core::ffi::c_double,
    mut EF: ::core::ffi::c_double,
    mut l: ::core::ffi::c_int,
    mut loopMAX: ::core::ffi::c_int,
) {
    let mut a: ::core::ffi::c_double = 0.0f64;
    let mut b: ::core::ffi::c_double = 1.0f64;
    if fabs(E1 - EF) < fabs(E2 - EF) {
        'port_c_scope_10620: {
            let mut tmp: ::core::ffi::c_double = a;
            a = b;
            b = tmp;
            tmp = E1;
            E1 = E2;
            E2 = tmp;
        }
    }
    let mut c: ::core::ffi::c_double = a;
    let mut E0: ::core::ffi::c_double = E1;
    let mut m: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
    let mut delta: ::core::ffi::c_double = 1.0e-5f64;
    let mut d: ::core::ffi::c_double = 0.;
    let mut E: ::core::ffi::c_double = 0.;
    if loopMAX < 1 as ::core::ffi::c_int {
        'port_c_scope_10611: {
            loopMAX = 1 as ::core::ffi::c_int;
        }
    }
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_10121: {
        i = 0 as ::core::ffi::c_int;
        'port_func_Brent_for: while i < loopMAX {
            'port_c_scope_10125: {
                let mut s: ::core::ffi::c_double = if E1 != E0 && E2 != E0 {
                    a * (E2 - EF) * (E0 - EF) / ((E1 - E2) * (E1 - E0))
                        + b * (E1 - EF) * (E0 - EF) / ((E2 - E1) * (E2 - E0))
                        + c * (E1 - EF) * (E2 - EF) / ((E0 - E1) * (E0 - E2))
                } else {
                    b - (E2 - EF) * (b - a) / (E2 - E1)
                };
                if CGlobals::switch_Eigen_Newton == 0 {
                    vectorize(s, k1, k2, k3, 3 as ::core::ffi::c_int);
                    *E3 = EF;
                    break 'port_func_Brent_for;
                } else {
                    let mut t: ::core::ffi::c_double = 0.25f64 * (3.0f64 * a + b);
                    let mut u: ::core::ffi::c_double = 0.;
                    if s >= t && s >= b
                        || s <= t && s <= b
                        || m != 0 && {
                            u = fabs(b - c);
                            fabs(s - b) >= 0.5f64 * u
                        }
                        || m == 0 && {
                            u = fabs(c - d);
                            fabs(s - b) >= 0.5f64 * u
                        }
                        || u < delta
                    {
                        'port_c_scope_10460: {
                            s = 0.5f64 * (a + b);
                            m = 1 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_10461: {
                            m = 0 as ::core::ffi::c_int;
                        }
                    }
                    vectorize(s, k1, k2, k3, 3 as ::core::ffi::c_int);
                    EigenValue_Problem(
                        *k3.offset(0 as ::core::ffi::c_int as isize),
                        *k3.offset(1 as ::core::ffi::c_int as isize),
                        *k3.offset(2 as ::core::ffi::c_int as isize),
                        0 as ::core::ffi::c_int,
                    );
                    *E3 = *CGlobals::EIGEN.offset(l as isize);
                    d = c;
                    E = E0;
                    c = b;
                    E0 = E2;
                    if E1 > EF && *E3 < EF || E1 < EF && *E3 > EF {
                        'port_c_scope_10210: {
                            b = s;
                            E2 = *E3;
                        }
                    } else {
                        'port_c_scope_10211: {
                            a = s;
                            E1 = *E3;
                        }
                    }
                    if fabs(E1 - EF) < fabs(E2 - EF) {
                        'port_c_scope_10159: {
                            let mut tmp: ::core::ffi::c_double = a;
                            a = b;
                            b = tmp;
                            tmp = E1;
                            E1 = E2;
                            E2 = tmp;
                        }
                    }
                    if fabs(*E3 - EF) <= delta {
                        break 'port_func_Brent_for;
                    }
                    i += 1;
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn func_periodicity(
    mut tail_Cc: *mut ::core::ffi::c_int,
    mut count_Pair3M: ::core::ffi::c_int,
    mut trace_Cc: *mut ::core::ffi::c_int,
    mut k_index_hitD: *mut *mut ::core::ffi::c_int,
    mut pair_hit3M: *mut *mut ::core::ffi::c_int,
    mut k1_domain: ::core::ffi::c_int,
    mut k2_domain: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut hit_Periodicity: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    'port_c_scope_9244: {
        i = 0 as ::core::ffi::c_int;
        while i < count_Pair3M {
            'port_c_scope_9254: {
                j = 0 as ::core::ffi::c_int;
                while j < 2 as ::core::ffi::c_int {
                    if *trace_Cc.offset(i as isize) == 0 as ::core::ffi::c_int
                        && (*(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                            .offset(*tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize)
                            + 1 as ::core::ffi::c_int
                            == *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize)).offset(
                                *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                        as isize,
                                ) as isize,
                            )
                            && *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                .offset(*tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize)
                                == *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(*(*pair_hit3M.offset(i as isize)).offset(
                                        (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) as isize)
                            && *tail_Cc.offset(0 as ::core::ffi::c_int as isize)
                                == 2 as ::core::ffi::c_int
                            && *(*pair_hit3M.offset(i as isize)).offset(
                                (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int) as isize,
                            ) == 2 as ::core::ffi::c_int
                            && *tail_Cc.offset(2 as ::core::ffi::c_int as isize) == k1_domain
                            && *(*pair_hit3M.offset(i as isize)).offset(
                                (4 as ::core::ffi::c_int * j + 2 as ::core::ffi::c_int) as isize,
                            ) == 0 as ::core::ffi::c_int
                            && *tail_Cc.offset(3 as ::core::ffi::c_int as isize)
                                == *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 3 as ::core::ffi::c_int)
                                        as isize,
                                )
                            || *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                                .offset(*tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize)
                                == *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(*(*pair_hit3M.offset(i as isize)).offset(
                                        (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) as isize)
                                    + 1 as ::core::ffi::c_int
                                && *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(
                                        *tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize
                                    )
                                    == *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(*(*pair_hit3M.offset(i as isize)).offset(
                                            (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) as isize)
                                && *tail_Cc.offset(0 as ::core::ffi::c_int as isize)
                                    == 2 as ::core::ffi::c_int
                                && *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                        as isize,
                                ) == 2 as ::core::ffi::c_int
                                && *tail_Cc.offset(2 as ::core::ffi::c_int as isize)
                                    == 0 as ::core::ffi::c_int
                                && *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 2 as ::core::ffi::c_int)
                                        as isize,
                                ) == k1_domain
                                && *tail_Cc.offset(3 as ::core::ffi::c_int as isize)
                                    == *(*pair_hit3M.offset(i as isize)).offset(
                                        (4 as ::core::ffi::c_int * j + 3 as ::core::ffi::c_int)
                                            as isize,
                                    )
                            || *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                                .offset(*tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize)
                                == *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(*(*pair_hit3M.offset(i as isize)).offset(
                                        (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) as isize)
                                && *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(
                                        *tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize
                                    )
                                    + 1 as ::core::ffi::c_int
                                    == *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(*(*pair_hit3M.offset(i as isize)).offset(
                                            (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) as isize)
                                && *tail_Cc.offset(0 as ::core::ffi::c_int as isize)
                                    == 1 as ::core::ffi::c_int
                                && *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                        as isize,
                                ) == 1 as ::core::ffi::c_int
                                && *tail_Cc.offset(3 as ::core::ffi::c_int as isize) == k2_domain
                                && *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 3 as ::core::ffi::c_int)
                                        as isize,
                                ) == 0 as ::core::ffi::c_int
                                && *tail_Cc.offset(2 as ::core::ffi::c_int as isize)
                                    == *(*pair_hit3M.offset(i as isize)).offset(
                                        (4 as ::core::ffi::c_int * j + 2 as ::core::ffi::c_int)
                                            as isize,
                                    )
                            || *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                                .offset(*tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize)
                                == *(*k_index_hitD.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(*(*pair_hit3M.offset(i as isize)).offset(
                                        (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ) as isize)
                                && *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(
                                        *tail_Cc.offset(1 as ::core::ffi::c_int as isize) as isize
                                    )
                                    == *(*k_index_hitD.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(*(*pair_hit3M.offset(i as isize)).offset(
                                            (4 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                as isize,
                                        ) as isize)
                                        + 1 as ::core::ffi::c_int
                                && *tail_Cc.offset(0 as ::core::ffi::c_int as isize)
                                    == 1 as ::core::ffi::c_int
                                && *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 0 as ::core::ffi::c_int)
                                        as isize,
                                ) == 1 as ::core::ffi::c_int
                                && *tail_Cc.offset(3 as ::core::ffi::c_int as isize)
                                    == 0 as ::core::ffi::c_int
                                && *(*pair_hit3M.offset(i as isize)).offset(
                                    (4 as ::core::ffi::c_int * j + 3 as ::core::ffi::c_int)
                                        as isize,
                                ) == k2_domain
                                && *tail_Cc.offset(2 as ::core::ffi::c_int as isize)
                                    == *(*pair_hit3M.offset(i as isize)).offset(
                                        (4 as ::core::ffi::c_int * j + 2 as ::core::ffi::c_int)
                                            as isize,
                                    ))
                    {
                        *tail_Cc.offset(0 as ::core::ffi::c_int as isize) = *(*pair_hit3M
                            .offset(i as isize))
                        .offset(
                            (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                + 0 as ::core::ffi::c_int) as isize,
                        );
                        *tail_Cc.offset(1 as ::core::ffi::c_int as isize) = *(*pair_hit3M
                            .offset(i as isize))
                        .offset(
                            (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                + 1 as ::core::ffi::c_int) as isize,
                        );
                        *tail_Cc.offset(2 as ::core::ffi::c_int as isize) = *(*pair_hit3M
                            .offset(i as isize))
                        .offset(
                            (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                + 2 as ::core::ffi::c_int) as isize,
                        );
                        *tail_Cc.offset(3 as ::core::ffi::c_int as isize) = *(*pair_hit3M
                            .offset(i as isize))
                        .offset(
                            (4 as ::core::ffi::c_int * abs(j - 1 as ::core::ffi::c_int)
                                + 3 as ::core::ffi::c_int) as isize,
                        );
                        *trace_Cc.offset(i as isize) = 1 as ::core::ffi::c_int;
                        hit_Periodicity += 1;
                        break;
                    } else {
                        j += 1;
                    }
                }
            }
            if hit_Periodicity > 0 as ::core::ffi::c_int {
                break;
            }
            i += 1;
        }
    }
    return hit_Periodicity;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{kSpin, ompi_predefined_communicator_t, ompi_predefined_datatype_t, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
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
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT1: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut k_CNT: [::core::ffi::c_double; 3];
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
        pub(super) static mut k2_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_3mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k2_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k1_domain: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut kRange_3mesh: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut kRange_domain: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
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

pub const MPI_INT: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_int).cast();
