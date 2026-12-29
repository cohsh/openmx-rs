// Original source: source/GridCalc.c (GridCalc.o without -DSIGMAEK, GC.o with -DSIGMAEK).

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
    fn GridCalc();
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
pub unsafe extern "C" fn GridCalc() -> ::core::ffi::c_int;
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
    let mut MulP_Cc: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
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
    let mut fo_inp: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fo_wf: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut data_Count: ::core::ffi::c_int = 0;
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
    let mut OrbMulP_Cc: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_Cc: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut i_height: ::core::ffi::c_int = 0;
    let mut k3_height: ::core::ffi::c_int = 0;
    let mut kRange_height: ::core::ffi::c_double = 0.;
    let mut calcBandbyband: ::core::ffi::c_int = 0;
    let mut calcBandMax: ::core::ffi::c_int = 0;
    let mut calcBandMin: ::core::ffi::c_int = 0;
    let mut numK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut recvCount: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut displs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MulP_CcDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut OrbMulP_CcDivision: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_CcDivision: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    #[cfg(not(SIGMAEK))]
    {
        CGlobals::mode = ::core::mem::transmute::<
            Option<unsafe extern "C" fn() -> ()>,
            Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
        >(Some(GridCalc)) as kSpin;
    }
    #[cfg(SIGMAEK)]
    {
        CGlobals::mode = Some(GridCalc as unsafe extern "C" fn() -> ::core::ffi::c_int);
    }
    #[cfg(not(SIGMAEK))]
    {
        MPI_Init(&raw mut argc, &raw mut argv);
    }
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut num_procs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myrank);
    dtime(&raw mut TStime);
    if myrank == 0 as ::core::ffi::c_int {
        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
    fflush(CGlobals::stdout);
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
            'port_c_scope_16866: {
                fo_inp = 1 as ::core::ffi::c_int;
                if myrank == 0 as ::core::ffi::c_int {
                    printf(
                        b"open \"%s\" file... \n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
                    );
                }
                fflush(CGlobals::stdout);
                fclose(fp);
            }
        } else {
            'port_c_scope_16867: {
                fo_inp = 0 as ::core::ffi::c_int;
                if myrank == 0 as ::core::ffi::c_int {
                    printf(
                        b"Cannot open \"%s\" file.\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
                    );
                }
                fflush(CGlobals::stdout);
            }
        }
    }
    #[cfg(SIGMAEK)]
    {
        fo_inp = 1 as ::core::ffi::c_int;
    }
    if fo_inp == 1 as ::core::ffi::c_int {
        'port_c_scope_16497: {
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
                'port_c_scope_16775: {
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
            input_double(
                b"kRange.height\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut kRange_height,
                0.0f64,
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
                'port_c_scope_16535: {
                    if calcBandMin == 0 as ::core::ffi::c_int
                        || calcBandMax == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_16538: {
                            PRINTFF!(b"Error: Check the keywords 'Calc.Band.Max' and 'Calc.Band.Min'.\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,);
                            #[cfg(not(SIGMAEK))]
                            {
                                MPI_Finalize();
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    } else if calcBandMax < calcBandMin {
                        'port_c_scope_16541: {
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
    #[cfg(not(SIGMAEK))]
    {
        if fo_inp == 1 as ::core::ffi::c_int {
            'port_c_scope_16418: {
                fp = fopen(
                    &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp != NULL.cast::<FILE>() {
                    'port_c_scope_16421: {
                        fo_wf = 1 as ::core::ffi::c_int;
                        if myrank == 0 as ::core::ffi::c_int {
                            printf(
                                b"\nInput filename is \"%s\"  \n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                            );
                        }
                        fflush(CGlobals::stdout);
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_16422: {
                        fo_wf = 0 as ::core::ffi::c_int;
                        if myrank == 0 as ::core::ffi::c_int {
                            printf(
                                b"Cannot open *.scfout File. \"%s\" is not found.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                            );
                        }
                        fflush(CGlobals::stdout);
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
        'port_c_scope_8877: {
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
                'port_c_scope_16362: {
                    PRINTFF!(
                        b"Error: \"GridCalc\" is available only for non-collinear cases.\n\0"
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
            'port_c_scope_8885: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_16183: {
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
            'port_c_scope_8887: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_16140: {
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
            'port_c_scope_8889: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_16071: {
                        let fresh1 = &raw mut *ClaOrb.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul((TNO_MAX + 1 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_16073: {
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
                'port_c_scope_16034: {
                    Classify_OrbNum(ClaOrb, An2Spe, 1 as ::core::ffi::c_int);
                }
            } else {
                'port_c_scope_16035: {
                    Classify_OrbNum(ClaOrb, An2Spe, 0 as ::core::ffi::c_int);
                }
            }
            ClaOrb_MAX[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            'port_c_scope_8893: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_15972: {
                        'port_c_scope_15973: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= TNO_MAX {
                                'port_c_scope_15977: {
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
            'port_c_scope_8898: {
                i = 0 as ::core::ffi::c_int;
                while i <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_15523: {
                        let fresh2 = &raw mut *OrbName.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_char;
                        if i == 0 as ::core::ffi::c_int {
                            'port_c_scope_15527: {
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
                            'port_c_scope_15530: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_15815: {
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
                            'port_c_scope_15533: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_15726: {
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
                            'port_c_scope_15536: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 3 as ::core::ffi::c_int
                                {
                                    'port_c_scope_15637: {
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
                            'port_c_scope_15537: {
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
            'port_c_scope_8900: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_15499: {
                        k += *CGlobals::Total_NumOrbs.offset(i as isize);
                    }
                    i += 1;
                }
            }
            n = k - 1 as ::core::ffi::c_int;
            n2 = 2 as ::core::ffi::c_int * k + 2 as ::core::ffi::c_int;
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_15376: {
                    printf(
                        b"########### ORBITAL DATA ##################\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"ClaOrb_MAX[0]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        ClaOrb_MAX[0 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"ClaOrb_MAX[1]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        ClaOrb_MAX[1 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"Total Band (2*n):%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        n2 - 4 as ::core::ffi::c_int,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"Central (%10.6lf %10.6lf %10.6lf)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                        CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                        CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"###########################################\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_15186: {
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
                        b"                    \n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fclose(fp1);
                    'port_c_scope_15192: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                            'port_c_scope_15268: {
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
                                    &raw mut *(&raw mut OrbSym as *mut [::core::ffi::c_char; 2])
                                        .offset(i1 as isize)
                                        as *mut ::core::ffi::c_char,
                                );
                                fp1 = fopen(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fputs(
                                    b"                    \n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fclose(fp1);
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_15193: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                            'port_c_scope_15197: {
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
                                fp1 = fopen(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fputs(
                                    b"                    \n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fclose(fp1);
                            }
                            i1 += 1;
                        }
                    }
                }
            }
            size_Tknum = (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                * k3_height;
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
            'port_c_scope_8911: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_15087: {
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
            'port_c_scope_8913: {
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
            'port_c_scope_8915: {
                i = 0 as ::core::ffi::c_int;
                while i < (size_Tknum + 1 as ::core::ffi::c_int) * n2 + 1 as ::core::ffi::c_int {
                    *EIGEN_MP.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            if myrank == 0 as ::core::ffi::c_int {
                printf(
                    b"########### EIGEN VALUE ###################\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            fflush(CGlobals::stdout);
            dtime(&raw mut Stime);
            'port_c_scope_8919: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::k1_3mesh {
                    'port_c_scope_14408: {
                        if CGlobals::k1_3mesh == 1 as ::core::ffi::c_int {
                            'port_c_scope_14940: {
                                k1 = 0.0f64;
                            }
                        } else {
                            'port_c_scope_14941: {
                                k1 = -CGlobals::kRange_3mesh[0 as ::core::ffi::c_int as usize]
                                    + 2.0f64
                                        * CGlobals::kRange_3mesh[0 as ::core::ffi::c_int as usize]
                                        * (2.0f64 * i as ::core::ffi::c_double)
                                        / (2.0f64 * CGlobals::k1_3mesh as ::core::ffi::c_double);
                            }
                        }
                        'port_c_scope_14410: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= CGlobals::k2_3mesh {
                                'port_c_scope_14414: {
                                    if CGlobals::k2_3mesh == 1 as ::core::ffi::c_int {
                                        'port_c_scope_14891: {
                                            k2 = 0.0f64;
                                        }
                                    } else {
                                        'port_c_scope_14892: {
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
                                    'port_c_scope_14416: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < k3_height {
                                            'port_c_scope_14420: {
                                                if k3_height == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_14847: {
                                                        k3 = 0.0f64;
                                                    }
                                                } else {
                                                    'port_c_scope_14848: {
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
                                                    'port_c_scope_14424: {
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
                                                    'port_c_scope_14427: {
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
                                                    'port_c_scope_14430: {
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
            T_knum = size_Tknum;
            'port_c_scope_8921: {
                i = 0 as ::core::ffi::c_int;
                while i < num_procs {
                    'port_c_scope_14251: {
                        if T_knum <= i {
                            'port_c_scope_14254: {
                                *S_knum.offset(i as isize) = -(10 as ::core::ffi::c_int);
                                *E_knum.offset(i as isize) = -(100 as ::core::ffi::c_int);
                            }
                        } else if T_knum <= num_procs {
                            'port_c_scope_14257: {
                                *S_knum.offset(i as isize) = i;
                                *E_knum.offset(i as isize) = i;
                            }
                        } else {
                            'port_c_scope_14258: {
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
            numK = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_8923: {
                j = 0 as ::core::ffi::c_int;
                while j < num_procs {
                    'port_c_scope_14188: {
                        *numK.offset(j as isize) = *E_knum.offset(j as isize)
                            - *S_knum.offset(j as isize)
                            + 1 as ::core::ffi::c_int;
                        if *numK.offset(j as isize) <= 0 as ::core::ffi::c_int {
                            'port_c_scope_14192: {
                                *numK.offset(j as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                    }
                    j += 1;
                }
            }
            'port_c_scope_8924: {
                j = *S_knum.offset(myrank as isize);
                while j <= *E_knum.offset(myrank as isize) {
                    'port_c_scope_14101: {
                        EigenValue_Problem(
                            *(*k_xyz.offset(0 as ::core::ffi::c_int as isize)).offset(j as isize),
                            *(*k_xyz.offset(1 as ::core::ffi::c_int as isize)).offset(j as isize),
                            *(*k_xyz.offset(2 as ::core::ffi::c_int as isize)).offset(j as isize),
                            0 as ::core::ffi::c_int,
                        );
                        'port_c_scope_14103: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_14107: {
                                    *EIGEN_MP.offset((j * n2 + l) as isize) =
                                        *CGlobals::EIGEN.offset(l as isize);
                                }
                                l += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            'port_c_scope_8925: {
                i = 0 as ::core::ffi::c_int;
                while i < num_procs {
                    'port_c_scope_14017: {
                        if *S_knum.offset(i as isize) >= 0 as ::core::ffi::c_int {
                            'port_c_scope_14049: {
                                k = *S_knum.offset(i as isize) * n2;
                                l = *numK.offset(i as isize) * n2;
                            }
                        } else {
                            'port_c_scope_14050: {
                                k = 0 as ::core::ffi::c_int;
                                l = 0 as ::core::ffi::c_int;
                            }
                        }
                        MPI_Bcast(
                            EIGEN_MP.offset(k as isize) as *mut ::core::ffi::c_void,
                            l,
                            MPI_DOUBLE,
                            i,
                            MPI_COMM_WORLD,
                        );
                    }
                    i += 1;
                }
            }
            if calcBandbyband == 0 {
                'port_c_scope_13760: {
                    CGlobals::l_min = 0 as ::core::ffi::c_int;
                    CGlobals::l_max = 0 as ::core::ffi::c_int;
                    CGlobals::l_cal = 0 as ::core::ffi::c_int;
                    'port_c_scope_13764: {
                        l = 1 as ::core::ffi::c_int;
                        while l <= 2 as ::core::ffi::c_int * n {
                            'port_c_scope_13812: {
                                E1 = *EIGEN_MP.offset((0 as ::core::ffi::c_int + l) as isize);
                                E2 = *EIGEN_MP.offset((0 as ::core::ffi::c_int + l) as isize);
                                'port_c_scope_13815: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < size_Tknum {
                                        'port_c_scope_13901: {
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
                                if (CGlobals::E_Range[0 as ::core::ffi::c_int as usize] - E1)
                                    * (CGlobals::E_Range[1 as ::core::ffi::c_int as usize] - E1)
                                    <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                    || (CGlobals::E_Range[0 as ::core::ffi::c_int as usize] - E2)
                                        * (CGlobals::E_Range[1 as ::core::ffi::c_int as usize] - E2)
                                        <= 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                {
                                    'port_c_scope_13818: {
                                        if CGlobals::l_cal == 0 as ::core::ffi::c_int {
                                            'port_c_scope_13821: {
                                                CGlobals::l_cal = 1 as ::core::ffi::c_int;
                                                CGlobals::l_min = l;
                                                CGlobals::l_max = l;
                                            }
                                        } else if CGlobals::l_cal > 0 as ::core::ffi::c_int {
                                            'port_c_scope_13824: {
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
                    if CGlobals::l_cal == 0 as ::core::ffi::c_int {
                        'port_c_scope_13768: {
                            PRINTFF!(
                                b"Error: No bands are found.\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            #[cfg(not(SIGMAEK))]
                            {
                                MPI_Finalize();
                            }
                            return 0 as ::core::ffi::c_int;
                        }
                    }
                }
            }
            if calcBandbyband != 0 {
                'port_c_scope_13734: {
                    CGlobals::l_max = calcBandMax;
                    CGlobals::l_min = calcBandMin;
                    CGlobals::l_cal = CGlobals::l_max - CGlobals::l_min + 1 as ::core::ffi::c_int;
                }
            }
            if myrank == 0 as ::core::ffi::c_int {
                printf(
                    b"The number of BANDs %4d (%4d->%4d)\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    CGlobals::l_cal,
                    CGlobals::l_min,
                    CGlobals::l_max,
                );
            }
            fflush(CGlobals::stdout);
            CGlobals::Data_MulP = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8931: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_13568: {
                        let fresh4 = &raw mut *CGlobals::Data_MulP.offset(i as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::l_cal as size_t),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13570: {
                            l = 0 as ::core::ffi::c_int;
                            while l < CGlobals::l_cal {
                                'port_c_scope_13574: {
                                    let fresh5 = &raw mut *(*CGlobals::Data_MulP
                                        .offset(i as isize))
                                    .offset(l as isize);
                                    *fresh5 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_13576: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= CGlobals::atomnum {
                                            'port_c_scope_13580: {
                                                let fresh6 = &raw mut *(*(*CGlobals::Data_MulP
                                                    .offset(i as isize))
                                                .offset(l as isize))
                                                .offset(j as isize);
                                                *fresh6 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            (TNO_MAX + 1 as ::core::ffi::c_int) as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_13582: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k <= TNO_MAX {
                                                        *(*(*(*CGlobals::Data_MulP
                                                            .offset(i as isize))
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
                    i += 1;
                }
            }
            MulP_Cc = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8933: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_13445: {
                        let fresh7 = &raw mut *MulP_Cc.offset(i as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::l_cal as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_13449: {
                                'port_c_scope_13450: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::l_cal {
                                        'port_c_scope_13454: {
                                            let fresh8 = &raw mut *(*MulP_Cc.offset(i as isize))
                                                .offset(j as isize);
                                            *fresh8 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    )
                                                    .wrapping_mul(
                                                        (size_Tknum + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_13456: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k
                                                    < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                        * (size_Tknum + 1 as ::core::ffi::c_int)
                                                {
                                                    *(*(*MulP_Cc.offset(i as isize))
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
                        }
                    }
                    i += 1;
                }
            }
            MulP_CcDivision = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8935: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_13326: {
                        let fresh9 = &raw mut *MulP_CcDivision.offset(i as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::l_cal as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13328: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::l_cal {
                                'port_c_scope_13332: {
                                    let fresh10 = &raw mut *(*MulP_CcDivision.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            )
                                            .wrapping_mul(*numK.offset(myrank as isize) as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_13334: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k
                                            < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                * *numK.offset(myrank as isize)
                                        {
                                            *(*(*MulP_CcDivision.offset(i as isize))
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
            OrbMulP_Cc = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8937: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_13153: {
                        let fresh11 = &raw mut *OrbMulP_Cc.offset(i as isize);
                        *fresh11 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13155: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                'port_c_scope_13159: {
                                    let fresh12 = &raw mut *(*OrbMulP_Cc.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::l_cal as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    if myrank == 0 as ::core::ffi::c_int {
                                        'port_c_scope_13163: {
                                            'port_c_scope_13164: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < CGlobals::l_cal {
                                                    'port_c_scope_13168: {
                                                        let fresh13 = &raw mut *(*(*OrbMulP_Cc
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize);
                                                        *fresh13 = malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                )
                                                                .wrapping_mul(
                                                                    (size_Tknum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                        'port_c_scope_13170: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l
                                                                < (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (size_Tknum
                                                                        + 1 as ::core::ffi::c_int)
                                                            {
                                                                *(*(*(*OrbMulP_Cc
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize) = 0.0f64;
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
                    i += 1;
                }
            }
            Orb2MulP_Cc = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8939: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_12979: {
                        let fresh14 = &raw mut *Orb2MulP_Cc.offset(i as isize);
                        *fresh14 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12981: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                'port_c_scope_12985: {
                                    let fresh15 = &raw mut *(*Orb2MulP_Cc.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh15 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::l_cal as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    if myrank == 0 as ::core::ffi::c_int {
                                        'port_c_scope_12989: {
                                            'port_c_scope_12990: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < CGlobals::l_cal {
                                                    'port_c_scope_12994: {
                                                        let fresh16 = &raw mut *(*(*Orb2MulP_Cc
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize);
                                                        *fresh16 = malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                )
                                                                .wrapping_mul(
                                                                    (size_Tknum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                        'port_c_scope_12996: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l
                                                                < (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (size_Tknum
                                                                        + 1 as ::core::ffi::c_int)
                                                            {
                                                                *(*(*(*Orb2MulP_Cc
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize) = 0.0f64;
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
                    i += 1;
                }
            }
            OrbMulP_CcDivision = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8941: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_12810: {
                        let fresh17 = &raw mut *OrbMulP_CcDivision.offset(i as isize);
                        *fresh17 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12812: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                'port_c_scope_12816: {
                                    let fresh18 = &raw mut *(*OrbMulP_CcDivision
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh18 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::l_cal as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12818: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::l_cal {
                                            'port_c_scope_12822: {
                                                let fresh19 = &raw mut *(*(*OrbMulP_CcDivision
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh19 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
                                                        .wrapping_mul(*numK.offset(myrank as isize) as size_t),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_12824: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l
                                                        < (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            * *numK.offset(myrank as isize)
                                                    {
                                                        *(*(*(*OrbMulP_CcDivision
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize) = 0.0f64;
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
                    i += 1;
                }
            }
            Orb2MulP_CcDivision = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8943: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_12641: {
                        let fresh20 = &raw mut *Orb2MulP_CcDivision.offset(i as isize);
                        *fresh20 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12643: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                'port_c_scope_12647: {
                                    let fresh21 = &raw mut *(*Orb2MulP_CcDivision
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh21 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::l_cal as size_t),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12649: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::l_cal {
                                            'port_c_scope_12653: {
                                                let fresh22 = &raw mut *(*(*Orb2MulP_CcDivision
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh22 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t)
                                                        .wrapping_mul(*numK.offset(myrank as isize) as size_t),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_12655: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l
                                                        < (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            * *numK.offset(myrank as isize)
                                                    {
                                                        *(*(*(*Orb2MulP_CcDivision
                                                            .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize) = 0.0f64;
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
                    i += 1;
                }
            }
            'port_c_scope_8944: {
                j = *S_knum.offset(myrank as isize);
                while j <= *E_knum.offset(myrank as isize) {
                    'port_c_scope_12046: {
                        EigenValue_Problem(
                            *(*k_xyz.offset(0 as ::core::ffi::c_int as isize)).offset(j as isize),
                            *(*k_xyz.offset(1 as ::core::ffi::c_int as isize)).offset(j as isize),
                            *(*k_xyz.offset(2 as ::core::ffi::c_int as isize)).offset(j as isize),
                            1 as ::core::ffi::c_int,
                        );
                        'port_c_scope_12048: {
                            l = CGlobals::l_min;
                            while l <= CGlobals::l_max {
                                'port_c_scope_12052: {
                                    'port_c_scope_12053: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::atomnum {
                                            'port_c_scope_12057: {
                                                'port_c_scope_12058: {
                                                    j1 = 0 as ::core::ffi::c_int;
                                                    while j1 < 4 as ::core::ffi::c_int {
                                                        'port_c_scope_12062: {
                                                            'port_c_scope_12063: {
                                                                i1 = 0 as ::core::ffi::c_int;
                                                                while i1
                                                                    < *CGlobals::Total_NumOrbs
                                                                        .offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    )
                                                                {
                                                                    'port_c_scope_12067: {
                                                                        *(*(*MulP_CcDivision.offset(j1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                ((j - *S_knum.offset(myrank as isize))
                                                                                    * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            )
                                                                            += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                .offset((l - CGlobals::l_min) as isize))
                                                                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(i1 as isize);
                                                                        *(*(*(*Orb2MulP_CcDivision.offset(j1 as isize))
                                                                            .offset(
                                                                                *(*ClaOrb.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(i1 as isize) as isize,
                                                                            ))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                ((j - *S_knum.offset(myrank as isize))
                                                                                    * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            )
                                                                            += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                .offset((l - CGlobals::l_min) as isize))
                                                                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(i1 as isize);
                                                                        if *(*ClaOrb
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(i1 as isize) == 0 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_12072: {
                                                                                *(*(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                    .offset(
                                                                                        ((j - *S_knum.offset(myrank as isize))
                                                                                            * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                    )
                                                                                    += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                        .offset((l - CGlobals::l_min) as isize))
                                                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize);
                                                                            }
                                                                        } else if *(*ClaOrb
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(i1 as isize) >= 1 as ::core::ffi::c_int
                                                                            && *(*ClaOrb
                                                                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(i1 as isize) <= 3 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_12075: {
                                                                                *(*(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                    .offset(
                                                                                        ((j - *S_knum.offset(myrank as isize))
                                                                                            * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                    )
                                                                                    += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                        .offset((l - CGlobals::l_min) as isize))
                                                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize);
                                                                            }
                                                                        } else if *(*ClaOrb
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(i1 as isize) >= 4 as ::core::ffi::c_int
                                                                            && *(*ClaOrb
                                                                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(i1 as isize) <= 8 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_12078: {
                                                                                *(*(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                    .offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                    .offset(
                                                                                        ((j - *S_knum.offset(myrank as isize))
                                                                                            * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                    )
                                                                                    += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                        .offset((l - CGlobals::l_min) as isize))
                                                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize);
                                                                            }
                                                                        } else if *(*ClaOrb
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(i1 as isize) >= 9 as ::core::ffi::c_int
                                                                            && *(*ClaOrb
                                                                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(i1 as isize) <= 15 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_12081: {
                                                                                *(*(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                    .offset(3 as ::core::ffi::c_int as isize))
                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                    .offset(
                                                                                        ((j - *S_knum.offset(myrank as isize))
                                                                                            * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                    )
                                                                                    += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                        .offset((l - CGlobals::l_min) as isize))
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
                                            i += 1;
                                        }
                                    }
                                }
                                l += 1;
                            }
                        }
                    }
                    j += 1;
                }
            }
            recvCount = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            displs = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            i2 = (CGlobals::atomnum + 1 as ::core::ffi::c_int) * *numK.offset(myrank as isize);
            'port_c_scope_8948: {
                j = 0 as ::core::ffi::c_int;
                while j < num_procs {
                    'port_c_scope_11958: {
                        *recvCount.offset(j as isize) = (CGlobals::atomnum
                            + 1 as ::core::ffi::c_int)
                            * *numK.offset(j as isize);
                        *displs.offset(j as isize) = *S_knum.offset(j as isize)
                            * (CGlobals::atomnum + 1 as ::core::ffi::c_int);
                    }
                    j += 1;
                }
            }
            'port_c_scope_8949: {
                j1 = 0 as ::core::ffi::c_int;
                while j1 < 4 as ::core::ffi::c_int {
                    'port_c_scope_11666: {
                        'port_c_scope_11667: {
                            l = CGlobals::l_min;
                            while l <= CGlobals::l_max {
                                'port_c_scope_11876: {
                                    MPI_Gatherv(
                                        *(*MulP_CcDivision.offset(j1 as isize))
                                            .offset((l - CGlobals::l_min) as isize)
                                            as *const ::core::ffi::c_void,
                                        i2,
                                        MPI_DOUBLE,
                                        *(*MulP_Cc.offset(j1 as isize))
                                            .offset((l - CGlobals::l_min) as isize)
                                            as *mut ::core::ffi::c_void,
                                        recvCount as *const ::core::ffi::c_int,
                                        displs as *const ::core::ffi::c_int,
                                        MPI_DOUBLE,
                                        0 as ::core::ffi::c_int,
                                        MPI_COMM_WORLD,
                                    );
                                }
                                l += 1;
                            }
                        }
                        'port_c_scope_11668: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                'port_c_scope_11777: {
                                    'port_c_scope_11778: {
                                        l = CGlobals::l_min;
                                        while l <= CGlobals::l_max {
                                            'port_c_scope_11782: {
                                                MPI_Gatherv(
                                                    *(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                        .offset(i as isize))
                                                    .offset((l - CGlobals::l_min) as isize)
                                                        as *const ::core::ffi::c_void,
                                                    i2,
                                                    MPI_DOUBLE,
                                                    *(*(*OrbMulP_Cc.offset(j1 as isize))
                                                        .offset(i as isize))
                                                    .offset((l - CGlobals::l_min) as isize)
                                                        as *mut ::core::ffi::c_void,
                                                    recvCount as *const ::core::ffi::c_int,
                                                    displs as *const ::core::ffi::c_int,
                                                    MPI_DOUBLE,
                                                    0 as ::core::ffi::c_int,
                                                    MPI_COMM_WORLD,
                                                );
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_11669: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                'port_c_scope_11673: {
                                    'port_c_scope_11674: {
                                        l = CGlobals::l_min;
                                        while l <= CGlobals::l_max {
                                            'port_c_scope_11678: {
                                                MPI_Gatherv(
                                                    *(*(*Orb2MulP_CcDivision.offset(j1 as isize))
                                                        .offset(i as isize))
                                                    .offset((l - CGlobals::l_min) as isize)
                                                        as *const ::core::ffi::c_void,
                                                    i2,
                                                    MPI_DOUBLE,
                                                    *(*(*Orb2MulP_Cc.offset(j1 as isize))
                                                        .offset(i as isize))
                                                    .offset((l - CGlobals::l_min) as isize)
                                                        as *mut ::core::ffi::c_void,
                                                    recvCount as *const ::core::ffi::c_int,
                                                    displs as *const ::core::ffi::c_int,
                                                    MPI_DOUBLE,
                                                    0 as ::core::ffi::c_int,
                                                    MPI_COMM_WORLD,
                                                );
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    j1 += 1;
                }
            }
            MPI_Barrier(MPI_COMM_WORLD);
            dtime(&raw mut Etime);
            Time_EIG = Etime - Stime;
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_9668: {
                    data_Count = 0 as ::core::ffi::c_int;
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
                    'port_c_scope_9673: {
                        l = CGlobals::l_min;
                        while l <= CGlobals::l_max {
                            'port_c_scope_11371: {
                                'port_c_scope_11372: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < k3_height
                                        * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                        * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                                    {
                                        'port_c_scope_11376: {
                                            data_Count += 1;
                                            Print_kxyzEig(
                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                l,
                                                *EIGEN_MP.offset((j * n2 + l) as isize),
                                            );
                                            fprintf(
                                                fp1,
                                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                            );
                                            'port_c_scope_11380: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::atomnum {
                                                    'port_c_scope_11392: {
                                                        fprintf(
                                                            fp1,
                                                            b"%20.16f %20.16f \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*MulP_Cc.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((l - CGlobals::l_min) as isize))
                                                            .offset(
                                                                (j * (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    + i)
                                                                    as isize,
                                                            ),
                                                            *(*(*MulP_Cc.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((l - CGlobals::l_min) as isize))
                                                            .offset(
                                                                (j * (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    + i)
                                                                    as isize,
                                                            ),
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"%20.16f %20.16f \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*MulP_Cc.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((l - CGlobals::l_min) as isize))
                                                            .offset(
                                                                (j * (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    + i)
                                                                    as isize,
                                                            ),
                                                            *(*(*MulP_Cc.offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset((l - CGlobals::l_min) as isize))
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
                            }
                            l += 1;
                        }
                    }
                    fclose(fp1);
                    'port_c_scope_9675: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                            'port_c_scope_11052: {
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
                                    &raw mut *(&raw mut OrbSym as *mut [::core::ffi::c_char; 2])
                                        .offset(i1 as isize)
                                        as *mut ::core::ffi::c_char,
                                );
                                fp1 = fopen(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                'port_c_scope_11057: {
                                    l = CGlobals::l_min;
                                    while l <= CGlobals::l_max {
                                        'port_c_scope_11067: {
                                            'port_c_scope_11068: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < k3_height
                                                    * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_11072: {
                                                        Print_kxyzEig(
                                                            &raw mut Pdata_s
                                                                as *mut ::core::ffi::c_char,
                                                            *(*k_xyz.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*k_xyz.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*k_xyz.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            l,
                                                            *EIGEN_MP.offset((j * n2 + l) as isize),
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"%s\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut Pdata_s
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        'port_c_scope_11075: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < CGlobals::atomnum {
                                                                'port_c_scope_11087: {
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%20.16f %20.16f \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        *(*(*(*OrbMulP_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            ),
                                                                        *(*(*(*OrbMulP_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            ),
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%20.16f %20.16f \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        *(*(*(*OrbMulP_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            ),
                                                                        *(*(*(*OrbMulP_Cc.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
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
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        l += 1;
                                    }
                                }
                                fclose(fp1);
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_9676: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                            'port_c_scope_10737: {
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
                                fp1 = fopen(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                'port_c_scope_10742: {
                                    l = CGlobals::l_min;
                                    while l <= CGlobals::l_max {
                                        'port_c_scope_10752: {
                                            'port_c_scope_10753: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < k3_height
                                                    * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                                    * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                                                {
                                                    'port_c_scope_10757: {
                                                        Print_kxyzEig(
                                                            &raw mut Pdata_s
                                                                as *mut ::core::ffi::c_char,
                                                            *(*k_xyz.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*k_xyz.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*k_xyz.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            l,
                                                            *EIGEN_MP.offset((j * n2 + l) as isize),
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"%s\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut Pdata_s
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        'port_c_scope_10760: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < CGlobals::atomnum {
                                                                'port_c_scope_10772: {
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%20.16f %20.16f \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        *(*(*(*Orb2MulP_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            ),
                                                                        *(*(*(*Orb2MulP_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            ),
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%20.16f %20.16f \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        *(*(*(*Orb2MulP_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                            ),
                                                                        *(*(*(*Orb2MulP_Cc.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(i1 as isize))
                                                                            .offset((l - CGlobals::l_min) as isize))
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
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        l += 1;
                                    }
                                }
                                fclose(fp1);
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_9677: {
                        l = CGlobals::l_min;
                        while l <= CGlobals::l_max {
                            'port_c_scope_10269: {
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
                                'port_c_scope_10273: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < k3_height
                                        * (CGlobals::k1_3mesh + 1 as ::core::ffi::c_int)
                                        * (CGlobals::k2_3mesh + 1 as ::core::ffi::c_int)
                                    {
                                        'port_c_scope_10283: {
                                            'port_c_scope_10284: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < 3 as ::core::ffi::c_int {
                                                    'port_c_scope_10592: {
                                                        fprintf(
                                                            fp1,
                                                            b"%10.6lf \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            CGlobals::rtv
                                                                [1 as ::core::ffi::c_int as usize]
                                                                [(i + 1 as ::core::ffi::c_int)
                                                                    as usize]
                                                                * *(*k_xyz.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(j as isize)
                                                                + CGlobals::rtv[2
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [(i + 1 as ::core::ffi::c_int)
                                                                        as usize]
                                                                    * *(*k_xyz.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize)
                                                                + CGlobals::rtv[3
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    [(i + 1 as ::core::ffi::c_int)
                                                                        as usize]
                                                                    * *(*k_xyz.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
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
                                            'port_c_scope_10289: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::atomnum {
                                                    'port_c_scope_10452: {
                                                        Re11 += *(*(*MulP_Cc.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
                                                        .offset(
                                                            (j * (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                + i)
                                                                as isize,
                                                        );
                                                        Re22 += *(*(*MulP_Cc.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
                                                        .offset(
                                                            (j * (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                + i)
                                                                as isize,
                                                        );
                                                        Re12 += *(*(*MulP_Cc.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
                                                        .offset(
                                                            (j * (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                + i)
                                                                as isize,
                                                        );
                                                        Im12 += *(*(*MulP_Cc.offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset((l - CGlobals::l_min) as isize))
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
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                CGlobals::MulP_VecScale
                                                    [0 as ::core::ffi::c_int as usize]
                                                    * (Nup[0 as ::core::ffi::c_int as usize]
                                                        - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * cos(Nphi[0 as ::core::ffi::c_int as usize]),
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf  \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                CGlobals::MulP_VecScale
                                                    [1 as ::core::ffi::c_int as usize]
                                                    * (Nup[0 as ::core::ffi::c_int as usize]
                                                        - Ndw[0 as ::core::ffi::c_int as usize])
                                                    * sin(Ntheta[0 as ::core::ffi::c_int as usize])
                                                    * sin(Nphi[0 as ::core::ffi::c_int as usize]),
                                            );
                                            fprintf(
                                                fp1,
                                                b"%10.6lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                CGlobals::MulP_VecScale
                                                    [2 as ::core::ffi::c_int as usize]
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
                            l += 1;
                        }
                    }
                    'port_c_scope_9678: {
                        l = CGlobals::l_min;
                        while l <= CGlobals::l_max {
                            'port_c_scope_9682: {
                                let mut fname_EV: [::core::ffi::c_char; 256] = [0; 256];
                                strcpy(
                                    &raw mut fname_EV as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                name_Nband(
                                    &raw mut fname_EV as *mut ::core::ffi::c_char,
                                    b".EigenMap_\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fp1 = fopen(
                                    &raw mut fname_EV as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                let mut count: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
                                'port_c_scope_9688: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::k1_3mesh {
                                        'port_c_scope_10084: {
                                            'port_c_scope_10085: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j <= CGlobals::k2_3mesh {
                                                    'port_c_scope_10097: {
                                                        'port_c_scope_10098: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < 3 as ::core::ffi::c_int {
                                                                'port_c_scope_10129: {
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%10.6lf \0" as *const u8 as *const ::core::ffi::c_char,
                                                                        CGlobals::rtv[1 as ::core::ffi::c_int
                                                                            as usize][(i + 1 as ::core::ffi::c_int) as usize]
                                                                            * *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(count as isize)
                                                                            + CGlobals::rtv[2 as ::core::ffi::c_int
                                                                                as usize][(i + 1 as ::core::ffi::c_int) as usize]
                                                                                * *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                                                    .offset(count as isize)
                                                                            + CGlobals::rtv[3 as ::core::ffi::c_int
                                                                                as usize][(i + 1 as ::core::ffi::c_int) as usize]
                                                                                * *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                                                    .offset(count as isize),
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        fprintf(
                                                            fp1,
                                                            b"%10.6lf\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *EIGEN_MP
                                                                .offset((count * n2 + l) as isize),
                                                        );
                                                        count += 1;
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            fputs(
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                fp1,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                fclose(fp1);
                                let mut fname_gp: [::core::ffi::c_char; 256] = [0; 256];
                                strcpy(
                                    &raw mut fname_gp as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                name_Nband(
                                    &raw mut fname_gp as *mut ::core::ffi::c_char,
                                    b".plotexample_\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    l,
                                );
                                fp1 = fopen(
                                    &raw mut fname_gp as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fputs(
                                    b"Bohr2Ang=1./0.529177249\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
                                    'port_c_scope_9942: {
                                        fprintf(
                                            fp1,
                                            b"xc=%f*Bohr2Ang\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                                        );
                                        fprintf(
                                            fp1,
                                            b"yc=%f*Bohr2Ang\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                                        );
                                    }
                                } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
                                    'port_c_scope_9945: {
                                        fprintf(
                                            fp1,
                                            b"xc=%f*Bohr2Ang\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::k_CNT1[1 as ::core::ffi::c_int as usize],
                                        );
                                        fprintf(
                                            fp1,
                                            b"yc=%f*Bohr2Ang\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                                        );
                                    }
                                } else if CGlobals::plane_3mesh == 3 as ::core::ffi::c_int {
                                    'port_c_scope_9948: {
                                        fprintf(
                                            fp1,
                                            b"xc=%f*Bohr2Ang\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::k_CNT1[2 as ::core::ffi::c_int as usize],
                                        );
                                        fprintf(
                                            fp1,
                                            b"yc=%f*Bohr2Ang\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::k_CNT1[0 as ::core::ffi::c_int as usize],
                                        );
                                    }
                                }
                                fputs(
                                    b"tics=0.2\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"reduction=1\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"#reduction=20\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"linewidth=3\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set size ratio -1\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set encoding iso\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set xlabel 'k_x (/\\305)'\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set ylabel 'k_y (/\\305)'\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set cblabel 'eV'\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set pm3d map\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set palette defined (-2 'blue', -1 'white', 0 'red')\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"set pm3d interpolate 5, 5\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"#set xtics tics\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"#set ytics tics\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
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
                                if CGlobals::plane_3mesh == 1 as ::core::ffi::c_int {
                                    'port_c_scope_9729: {
                                        fprintf(
                                            fp1,
                                            b"splot '%s.EigenMap_%d' using ($1*Bohr2Ang):($2*Bohr2Ang):4 notitle\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                        fprintf(
                                            fp1,
                                            b"replot '%s.Pxyz_%d' every reduction using ($1*Bohr2Ang):($2*Bohr2Ang):($3*Bohr2Ang):4:5:6 with vectors notitle linetype -1 linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                    }
                                } else if CGlobals::plane_3mesh == 2 as ::core::ffi::c_int {
                                    'port_c_scope_9732: {
                                        fprintf(
                                            fp1,
                                            b"splot '%s.EigenMap_%d' using ($2*Bohr2Ang):($3*Bohr2Ang):4 notitle\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                        fprintf(
                                            fp1,
                                            b"replot '%s.Pxyz_%d' every reduction using ($2*Bohr2Ang):($3*Bohr2Ang):($1*Bohr2Ang):5:6:4 with vectors notitle linetype -1 linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                    }
                                } else if CGlobals::plane_3mesh == 3 as ::core::ffi::c_int {
                                    'port_c_scope_9735: {
                                        fprintf(
                                            fp1,
                                            b"splot '%s.EigenMap_%d' using ($3*Bohr2Ang):($1*Bohr2Ang):4 notitle\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                        fprintf(
                                            fp1,
                                            b"replot '%s.Pxyz_%d' every reduction using ($3*Bohr2Ang):($1*Bohr2Ang):($2*Bohr2Ang):6:4:5 with vectors notitle linetype -1 linewidth linewidth\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                            l,
                                        );
                                    }
                                }
                                fputs(
                                    b"pause -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fclose(fp1);
                            }
                            l += 1;
                        }
                    }
                }
            }
            'port_c_scope_8954: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_9614: {
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_9628: {
                                'port_c_scope_9629: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::l_cal {
                                        'port_c_scope_9633: {
                                            free(*(*MulP_Cc.offset(i as isize)).offset(j as isize)
                                                as *mut ::core::ffi::c_void);
                                        }
                                        j += 1;
                                    }
                                }
                            }
                        }
                        free(*MulP_Cc.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(MulP_Cc as *mut ::core::ffi::c_void);
            free(numK as *mut ::core::ffi::c_void);
            free(recvCount as *mut ::core::ffi::c_void);
            free(displs as *mut ::core::ffi::c_void);
            'port_c_scope_8959: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_9536: {
                        'port_c_scope_9537: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::l_cal {
                                'port_c_scope_9552: {
                                    free(*(*MulP_CcDivision.offset(i as isize)).offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(*MulP_CcDivision.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(MulP_CcDivision as *mut ::core::ffi::c_void);
            'port_c_scope_8961: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_9444: {
                        'port_c_scope_9445: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                'port_c_scope_9460: {
                                    'port_c_scope_9461: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::l_cal {
                                            'port_c_scope_9480: {
                                                free(
                                                    *(*(*OrbMulP_CcDivision.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    free(
                                        *(*OrbMulP_CcDivision.offset(i as isize)).offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*OrbMulP_CcDivision.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(OrbMulP_CcDivision as *mut ::core::ffi::c_void);
            'port_c_scope_8963: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_9351: {
                        'port_c_scope_9352: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                'port_c_scope_9367: {
                                    'port_c_scope_9368: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::l_cal {
                                            'port_c_scope_9387: {
                                                free(
                                                    *(*(*Orb2MulP_CcDivision.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    free(
                                        *(*Orb2MulP_CcDivision.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*Orb2MulP_CcDivision.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(Orb2MulP_CcDivision as *mut ::core::ffi::c_void);
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_9244: {
                    printf(
                        b"Total MulP data:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        data_Count,
                    );
                    fflush(CGlobals::stdout);
                    printf(
                        b"###########################################\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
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
                        data_Count,
                        CGlobals::atomnum,
                    );
                    fclose(fp1);
                }
            }
            'port_c_scope_8966: {
                i = 0 as ::core::ffi::c_int;
                while i <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_9219: {
                        free(*OrbName.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(OrbName as *mut ::core::ffi::c_void);
            'port_c_scope_8968: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_9190: {
                        free(*k_xyz.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(k_xyz as *mut ::core::ffi::c_void);
            free(CGlobals::EIGEN as *mut ::core::ffi::c_void);
            free(EIGEN_MP as *mut ::core::ffi::c_void);
            'port_c_scope_8972: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_9147: {
                        free(*An2Spe.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(An2Spe as *mut ::core::ffi::c_void);
            'port_c_scope_8974: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_9117: {
                        free(*ClaOrb.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(ClaOrb as *mut ::core::ffi::c_void);
            'port_c_scope_8976: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_9025: {
                        'port_c_scope_9026: {
                            l = 0 as ::core::ffi::c_int;
                            while l < CGlobals::l_cal {
                                'port_c_scope_9042: {
                                    'port_c_scope_9043: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= CGlobals::atomnum {
                                            'port_c_scope_9063: {
                                                free(
                                                    *(*(*CGlobals::Data_MulP.offset(i as isize))
                                                        .offset(l as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::Data_MulP.offset(i as isize))
                                            .offset(l as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                l += 1;
                            }
                        }
                        free(*CGlobals::Data_MulP.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Data_MulP as *mut ::core::ffi::c_void);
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
        'port_c_scope_8784: {
            printf(
                b"############ CALC TIME ####################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            dtime(&raw mut TEtime);
            printf(
                b"  Total Calculation Time:%10.6lf (s)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                TEtime - TStime,
            );
            fflush(CGlobals::stdout);
            if fo_inp == 1 as ::core::ffi::c_int && fo_wf == 1 as ::core::ffi::c_int {
                'port_c_scope_8808: {
                    printf(
                        b"        Eigen Value Calc:%10.6lf (s)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        Time_EIG,
                    );
                    fflush(CGlobals::stdout);
                }
            }
            printf(
                b"###########################################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    #[cfg(not(SIGMAEK))]
    {
        MPI_Finalize();
    }
    return 0 as ::core::ffi::c_int;
}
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
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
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
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut TNO_MAX: ::core::ffi::c_int;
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
