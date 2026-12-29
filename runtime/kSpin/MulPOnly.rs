// Original source: source/MulPOnly.c (MulPOnly.o without -DSIGMAEK, MO.o with -DSIGMAEK).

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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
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
    fn MulPOnly();
    fn Print_kxyzEig(
        Pdata_s: *mut ::core::ffi::c_char,
        kx: ::core::ffi::c_double,
        ky: ::core::ffi::c_double,
        kz: ::core::ffi::c_double,
        l: ::core::ffi::c_int,
        EIG: ::core::ffi::c_double,
    );
    fn dtime(t: *mut ::core::ffi::c_double);
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_logical(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const asize10: ::core::ffi::c_int = 10 as ::core::ffi::c_int;

Port_SIGMAEK_definition! {
#[cfg(SIGMAEK)]
#[no_mangle]
pub unsafe extern "C" fn MulPOnly() -> ::core::ffi::c_int;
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
    let mut namelen: ::core::ffi::c_int = 0;
    let mut num_procs: ::core::ffi::c_int = 0;
    let mut myrank: ::core::ffi::c_int = 0;
    let mut Data_size: ::core::ffi::c_int = 0;
    let mut NBand_Cc: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut c: ::core::ffi::c_char = 0;
    let mut fname_kpoint: [::core::ffi::c_char; 256] = [0; 256];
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
    let mut E1: ::core::ffi::c_double = 0.;
    let mut E2: ::core::ffi::c_double = 0.;
    let mut EF: ::core::ffi::c_double = 0.;
    let mut k_xyz_Cc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EIGEN_MP: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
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
    let mut fo_inp: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut fo_wf: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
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
    let mut sizeMulP: ::core::ffi::c_int = if CGlobals::Spin_Dege != 0 {
        8 as ::core::ffi::c_int
    } else {
        4 as ::core::ffi::c_int
    };
    let mut l1: ::core::ffi::c_int = 0;
    let mut numK: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut recvCount: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut displs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MulP_CcDivision: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut OrbMulP_CcDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_CcDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    #[cfg(not(SIGMAEK))]
    {
        CGlobals::mode = ::core::mem::transmute::<
            Option<unsafe extern "C" fn() -> ()>,
            Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
        >(Some(MulPOnly)) as kSpin;
    }
    #[cfg(SIGMAEK)]
    {
        CGlobals::mode = Some(MulPOnly as unsafe extern "C" fn() -> ::core::ffi::c_int);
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
            'port_c_scope_14718: {
                fo_inp = 1 as ::core::ffi::c_int;
                if myrank == 0 as ::core::ffi::c_int {
                    printf(
                        b"open \"%s\" file... \n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
                    );
                }
                fclose(fp);
            }
        } else {
            'port_c_scope_14719: {
                fo_inp = 0 as ::core::ffi::c_int;
                if myrank == 0 as ::core::ffi::c_int {
                    printf(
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
        'port_c_scope_14615: {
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
            input_string(
                b"Filename.kpointdata\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname_kpoint as *mut ::core::ffi::c_char,
                b"default\0" as *const u8 as *const ::core::ffi::c_char,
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
            CGlobals::l_cal = CGlobals::Spin_Dege + 1 as ::core::ffi::c_int;
            input_close();
        }
    }
    #[cfg(not(SIGMAEK))]
    {
        if fo_inp == 1 as ::core::ffi::c_int {
            'port_c_scope_14549: {
                fp = fopen(
                    &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp != NULL.cast::<FILE>() {
                    'port_c_scope_14552: {
                        fo_wf = 1 as ::core::ffi::c_int;
                        if myrank == 0 as ::core::ffi::c_int {
                            printf(
                                b"\nInput filename is \"%s\"  \n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::fname_wf as *mut ::core::ffi::c_char,
                            );
                        }
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_14553: {
                        fo_wf = 0 as ::core::ffi::c_int;
                        if myrank == 0 as ::core::ffi::c_int {
                            printf(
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
        'port_c_scope_8816: {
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
                'port_c_scope_14488: {
                    PRINTFF!(
                        b"Error: \"MulPOnly\" is available only for non-collinear cases.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    #[cfg(not(SIGMAEK))]
                    {
                        MPI_Finalize();
                    }
                    return 0 as ::core::ffi::c_int;
                }
            }
            S_knum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            E_knum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(num_procs as size_t),
            ) as *mut ::core::ffi::c_int;
            TNO_MAX = 0 as ::core::ffi::c_int;
            'port_c_scope_8823: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_14434: {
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
            'port_c_scope_8825: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_14391: {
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
            'port_c_scope_8827: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_14322: {
                        let fresh1 = &raw mut *ClaOrb.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul((TNO_MAX + 1 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_14324: {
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
                'port_c_scope_14284: {
                    Classify_OrbNum(ClaOrb, An2Spe, 1 as ::core::ffi::c_int);
                }
            } else {
                'port_c_scope_14285: {
                    Classify_OrbNum(ClaOrb, An2Spe, 0 as ::core::ffi::c_int);
                }
            }
            ClaOrb_MAX[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            'port_c_scope_8831: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_14222: {
                        'port_c_scope_14223: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= TNO_MAX {
                                'port_c_scope_14227: {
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
            'port_c_scope_8836: {
                i = 0 as ::core::ffi::c_int;
                while i <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13773: {
                        let fresh2 = &raw mut *OrbName.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_char;
                        if i == 0 as ::core::ffi::c_int {
                            'port_c_scope_13777: {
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
                            'port_c_scope_13780: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 1 as ::core::ffi::c_int
                                {
                                    'port_c_scope_14065: {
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
                            'port_c_scope_13783: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13976: {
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
                            'port_c_scope_13786: {
                                if ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    < 3 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13887: {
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
                            'port_c_scope_13787: {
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
            'port_c_scope_8838: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_13749: {
                        k += *CGlobals::Total_NumOrbs.offset(i as isize);
                    }
                    i += 1;
                }
            }
            n = k - 1 as ::core::ffi::c_int;
            n2 = 2 as ::core::ffi::c_int * k + 2 as ::core::ffi::c_int;
            CGlobals::EIGEN = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(n2 as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_8842: {
                i = 0 as ::core::ffi::c_int;
                while i < n2 {
                    *CGlobals::EIGEN.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_13651: {
                    printf(
                        b"########### ORBITAL DATA ##################\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"ClaOrb_MAX[0]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        ClaOrb_MAX[0 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"ClaOrb_MAX[1]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        ClaOrb_MAX[1 as ::core::ffi::c_int as usize],
                    );
                    printf(
                        b"Total Band (2*n):%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        n2 - 4 as ::core::ffi::c_int,
                    );
                    printf(
                        b"###########################################\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            CGlobals::Data_MulP = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(4 as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8845: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_13507: {
                        let fresh3 = &raw mut *CGlobals::Data_MulP.offset(i as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::l_cal as size_t),
                        ) as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13509: {
                            l = 0 as ::core::ffi::c_int;
                            while l < CGlobals::l_cal {
                                'port_c_scope_13513: {
                                    let fresh4 = &raw mut *(*CGlobals::Data_MulP
                                        .offset(i as isize))
                                    .offset(l as isize);
                                    *fresh4 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_13515: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= CGlobals::atomnum {
                                            'port_c_scope_13519: {
                                                let fresh5 = &raw mut *(*(*CGlobals::Data_MulP
                                                    .offset(i as isize))
                                                .offset(l as isize))
                                                .offset(j as isize);
                                                *fresh5 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            (TNO_MAX + 1 as ::core::ffi::c_int) as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_13521: {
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
            fp = fopen(
                &raw mut fname_kpoint as *mut ::core::ffi::c_char,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_9070: {
                    fscanf(
                        fp,
                        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut Data_size,
                    );
                    k_xyz_Cc = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(3 as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_9073: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int {
                            'port_c_scope_13441: {
                                let fresh6 = &raw mut *k_xyz_Cc.offset(i as isize);
                                *fresh6 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (Data_size + 1 as ::core::ffi::c_int) as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            i += 1;
                        }
                    }
                    NBand_Cc = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((Data_size + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_9075: {
                        j = 0 as ::core::ffi::c_int;
                        while j < Data_size {
                            'port_c_scope_13211: {
                                fscanf(
                                    fp,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut k1,
                                );
                                fscanf(
                                    fp,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut k2,
                                );
                                fscanf(
                                    fp,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut k3,
                                );
                                *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                    .offset(j as isize) = (CGlobals::tv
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
                                *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                    .offset(j as isize) = (CGlobals::tv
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
                                *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                    .offset(j as isize) = (CGlobals::tv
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
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    NBand_Cc.offset(j as isize) as *mut ::core::ffi::c_int,
                                );
                            }
                            j += 1;
                        }
                    }
                    fclose(fp);
                    EIGEN_MP = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(((Data_size + 1 as ::core::ffi::c_int) * n2) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_9078: {
                        i = 0 as ::core::ffi::c_int;
                        while i < (Data_size + 1 as ::core::ffi::c_int) * n2 {
                            *EIGEN_MP.offset(i as isize) = 0.0f64;
                            i += 1;
                        }
                    }
                    MulP_Cc = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(sizeMulP as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_9080: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_13072: {
                                if myrank == 0 as ::core::ffi::c_int {
                                    'port_c_scope_13075: {
                                        let fresh7 = &raw mut *MulP_Cc.offset(i as isize);
                                        *fresh7 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                        as size_t,
                                                )
                                                .wrapping_mul(
                                                    (Data_size + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_13077: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k
                                                < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    * (Data_size + 1 as ::core::ffi::c_int)
                                            {
                                                'port_c_scope_13081: {
                                                    *(*MulP_Cc.offset(i as isize))
                                                        .offset(k as isize) = 0.0f64;
                                                }
                                                k += 1;
                                            }
                                        }
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    OrbMulP_Cc = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(sizeMulP as size_t),
                    ) as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_9082: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_12937: {
                                let fresh8 = &raw mut *OrbMulP_Cc.offset(i as isize);
                                *fresh8 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_12939: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_12943: {
                                            if myrank == 0 as ::core::ffi::c_int {
                                                'port_c_scope_12946: {
                                                    let fresh9 = &raw mut *(*OrbMulP_Cc
                                                        .offset(i as isize))
                                                    .offset(j as isize);
                                                    *fresh9 =
                                                        malloc(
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
                                                                    (Data_size
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_12948: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k
                                                            < (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                * (Data_size
                                                                    + 1 as ::core::ffi::c_int)
                                                        {
                                                            'port_c_scope_12952: {
                                                                *(*(*OrbMulP_Cc
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) = 0.0f64;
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
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(sizeMulP as size_t),
                    ) as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_9084: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_12801: {
                                let fresh10 = &raw mut *Orb2MulP_Cc.offset(i as isize);
                                *fresh10 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_12803: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_12807: {
                                            if myrank == 0 as ::core::ffi::c_int {
                                                'port_c_scope_12810: {
                                                    let fresh11 = &raw mut *(*Orb2MulP_Cc
                                                        .offset(i as isize))
                                                    .offset(j as isize);
                                                    *fresh11 =
                                                        malloc(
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
                                                                    (Data_size
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_12812: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k
                                                            < (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                * (Data_size
                                                                    + 1 as ::core::ffi::c_int)
                                                        {
                                                            'port_c_scope_12816: {
                                                                *(*(*Orb2MulP_Cc
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) = 0.0f64;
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
                    T_knum = Data_size;
                    'port_c_scope_9086: {
                        i = 0 as ::core::ffi::c_int;
                        while i < num_procs {
                            'port_c_scope_12644: {
                                if T_knum <= i {
                                    'port_c_scope_12647: {
                                        *S_knum.offset(i as isize) = -(10 as ::core::ffi::c_int);
                                        *E_knum.offset(i as isize) = -(100 as ::core::ffi::c_int);
                                    }
                                } else if T_knum <= num_procs {
                                    'port_c_scope_12650: {
                                        *S_knum.offset(i as isize) = i;
                                        *E_knum.offset(i as isize) = i;
                                    }
                                } else {
                                    'port_c_scope_12651: {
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
                    numK = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(num_procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_9088: {
                        j = 0 as ::core::ffi::c_int;
                        while j < num_procs {
                            'port_c_scope_12581: {
                                *numK.offset(j as isize) = *E_knum.offset(j as isize)
                                    - *S_knum.offset(j as isize)
                                    + 1 as ::core::ffi::c_int;
                                if *numK.offset(j as isize) <= 0 as ::core::ffi::c_int {
                                    'port_c_scope_12585: {
                                        *numK.offset(j as isize) = 0 as ::core::ffi::c_int;
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                    MulP_CcDivision = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(sizeMulP as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_9090: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_12497: {
                                let fresh12 = &raw mut *MulP_CcDivision.offset(i as isize);
                                *fresh12 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                        )
                                        .wrapping_mul(*numK.offset(myrank as isize) as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_12499: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j
                                        < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                            * *numK.offset(myrank as isize)
                                    {
                                        *(*MulP_CcDivision.offset(i as isize)).offset(j as isize) =
                                            0.0f64;
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    OrbMulP_CcDivision = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(sizeMulP as size_t),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_9092: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_12367: {
                                let fresh13 = &raw mut *OrbMulP_CcDivision.offset(i as isize);
                                *fresh13 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_12369: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_12373: {
                                            let fresh14 = &raw mut *(*OrbMulP_CcDivision
                                                .offset(i as isize))
                                            .offset(j as isize);
                                            *fresh14 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    )
                                                    .wrapping_mul(
                                                        *numK.offset(myrank as isize) as size_t
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_12375: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k
                                                    < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                        * *numK.offset(myrank as isize)
                                                {
                                                    *(*(*OrbMulP_CcDivision.offset(i as isize))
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
                    Orb2MulP_CcDivision = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(sizeMulP as size_t),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_9094: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_12237: {
                                let fresh15 = &raw mut *Orb2MulP_CcDivision.offset(i as isize);
                                *fresh15 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_12239: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_12243: {
                                            let fresh16 = &raw mut *(*Orb2MulP_CcDivision
                                                .offset(i as isize))
                                            .offset(j as isize);
                                            *fresh16 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    )
                                                    .wrapping_mul(
                                                        *numK.offset(myrank as isize) as size_t
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_12245: {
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
                    'port_c_scope_9095: {
                        j = *S_knum.offset(myrank as isize);
                        while j <= *E_knum.offset(myrank as isize) {
                            'port_c_scope_11471: {
                                if CGlobals::Spin_Dege == 0 {
                                    'port_c_scope_12150: {
                                        CGlobals::l_max = *NBand_Cc.offset(j as isize);
                                        CGlobals::l_min = CGlobals::l_max;
                                    }
                                } else {
                                    'port_c_scope_12151: {
                                        CGlobals::l_min = if *NBand_Cc.offset(j as isize)
                                            % 2 as ::core::ffi::c_int
                                            != 0
                                        {
                                            *NBand_Cc.offset(j as isize)
                                        } else {
                                            *NBand_Cc.offset(j as isize) - 1 as ::core::ffi::c_int
                                        };
                                        CGlobals::l_max = if *NBand_Cc.offset(j as isize)
                                            % 2 as ::core::ffi::c_int
                                            != 0
                                        {
                                            *NBand_Cc.offset(j as isize) + 1 as ::core::ffi::c_int
                                        } else {
                                            *NBand_Cc.offset(j as isize)
                                        };
                                    }
                                }
                                EigenValue_Problem(
                                    *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize),
                                    *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize),
                                    *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize),
                                    1 as ::core::ffi::c_int,
                                );
                                'port_c_scope_11474: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_12086: {
                                            *EIGEN_MP.offset((j * n2 + l) as isize) =
                                                *CGlobals::EIGEN.offset(l as isize);
                                        }
                                        l += 1;
                                    }
                                }
                                if CGlobals::Spin_Dege == 0 {
                                    'port_c_scope_12047: {
                                        l1 = 0 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_12048: {
                                        l1 = if *NBand_Cc.offset(j as isize)
                                            % 2 as ::core::ffi::c_int
                                            != 0
                                        {
                                            0 as ::core::ffi::c_int
                                        } else {
                                            1 as ::core::ffi::c_int
                                        };
                                        l2 = if *NBand_Cc.offset(j as isize)
                                            % 2 as ::core::ffi::c_int
                                            != 0
                                        {
                                            1 as ::core::ffi::c_int
                                        } else {
                                            0 as ::core::ffi::c_int
                                        };
                                    }
                                }
                                'port_c_scope_11476: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < CGlobals::atomnum {
                                        'port_c_scope_11480: {
                                            'port_c_scope_11481: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1 < 4 as ::core::ffi::c_int {
                                                    'port_c_scope_11485: {
                                                        'port_c_scope_11486: {
                                                            i1 = 0 as ::core::ffi::c_int;
                                                            while i1
                                                                < *CGlobals::Total_NumOrbs.offset(
                                                                    (i + 1 as ::core::ffi::c_int)
                                                                        as isize,
                                                                )
                                                            {
                                                                'port_c_scope_11490: {
                                                                    *(*(*Orb2MulP_CcDivision.offset(j1 as isize))
                                                                        .offset(
                                                                            *(*ClaOrb.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                .offset(i1 as isize) as isize,
                                                                        ))
                                                                        .offset(
                                                                            ((j - *S_knum.offset(myrank as isize))
                                                                                * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                        )
                                                                        += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                            .offset(l1 as isize))
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(i1 as isize);
                                                                    *(*MulP_CcDivision.offset(j1 as isize))
                                                                        .offset(
                                                                            ((j - *S_knum.offset(myrank as isize))
                                                                                * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                        )
                                                                        += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                            .offset(l1 as isize))
                                                                            .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                            .offset(i1 as isize);
                                                                    if *(*ClaOrb
                                                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                        .offset(i1 as isize) == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_11597: {
                                                                            *(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                )
                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                    .offset(l1 as isize))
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
                                                                        'port_c_scope_11600: {
                                                                            *(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                )
                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                    .offset(l1 as isize))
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
                                                                        'port_c_scope_11603: {
                                                                            *(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                )
                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                    .offset(l1 as isize))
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
                                                                        'port_c_scope_11606: {
                                                                            *(*(*OrbMulP_CcDivision.offset(j1 as isize))
                                                                                .offset(3 as ::core::ffi::c_int as isize))
                                                                                .offset(
                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                )
                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                    .offset(l1 as isize))
                                                                                    .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(i1 as isize);
                                                                        }
                                                                    }
                                                                    if CGlobals::Spin_Dege != 0 {
                                                                        'port_c_scope_11496: {
                                                                            *(*(*Orb2MulP_Cc
                                                                                .offset((j1 + 4 as ::core::ffi::c_int) as isize))
                                                                                .offset(
                                                                                    *(*ClaOrb.offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize) as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                )
                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                    .offset(l2 as isize))
                                                                                    .offset((i + 1 as ::core::ffi::c_int) as isize))
                                                                                    .offset(i1 as isize);
                                                                            *(*MulP_Cc.offset((j1 + 4 as ::core::ffi::c_int) as isize))
                                                                                .offset(
                                                                                    (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                                )
                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                    .offset(l2 as isize))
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
                            j += 1;
                        }
                    }
                    'port_c_scope_9096: {
                        i = 0 as ::core::ffi::c_int;
                        while i < num_procs {
                            'port_c_scope_11386: {
                                if *S_knum.offset(i as isize) >= 0 as ::core::ffi::c_int {
                                    'port_c_scope_11419: {
                                        k = *S_knum.offset(i as isize) * n2;
                                        l = *numK.offset(i as isize) * n2;
                                    }
                                } else {
                                    'port_c_scope_11420: {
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
                    recvCount = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(num_procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    displs = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(num_procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    i2 = (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                        * *numK.offset(myrank as isize);
                    'port_c_scope_9100: {
                        j = 0 as ::core::ffi::c_int;
                        while j < num_procs {
                            'port_c_scope_11298: {
                                *recvCount.offset(j as isize) = (CGlobals::atomnum
                                    + 1 as ::core::ffi::c_int)
                                    * *numK.offset(j as isize);
                                *displs.offset(j as isize) = *S_knum.offset(j as isize)
                                    * (CGlobals::atomnum + 1 as ::core::ffi::c_int);
                            }
                            j += 1;
                        }
                    }
                    'port_c_scope_9101: {
                        j1 = 0 as ::core::ffi::c_int;
                        while j1 < sizeMulP {
                            'port_c_scope_11084: {
                                MPI_Gatherv(
                                    *MulP_CcDivision.offset(j1 as isize)
                                        as *const ::core::ffi::c_void,
                                    i2,
                                    MPI_DOUBLE,
                                    *MulP_Cc.offset(j1 as isize) as *mut ::core::ffi::c_void,
                                    recvCount as *const ::core::ffi::c_int,
                                    displs as *const ::core::ffi::c_int,
                                    MPI_DOUBLE,
                                    0 as ::core::ffi::c_int,
                                    MPI_COMM_WORLD,
                                );
                                'port_c_scope_11086: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_11172: {
                                            MPI_Gatherv(
                                                *(*OrbMulP_CcDivision.offset(j1 as isize))
                                                    .offset(i1 as isize)
                                                    as *const ::core::ffi::c_void,
                                                i2,
                                                MPI_DOUBLE,
                                                *(*OrbMulP_Cc.offset(j1 as isize))
                                                    .offset(i1 as isize)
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
                                'port_c_scope_11087: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_11091: {
                                            MPI_Gatherv(
                                                *(*Orb2MulP_CcDivision.offset(j1 as isize))
                                                    .offset(i1 as isize)
                                                    as *const ::core::ffi::c_void,
                                                i2,
                                                MPI_DOUBLE,
                                                *(*Orb2MulP_Cc.offset(j1 as isize))
                                                    .offset(i1 as isize)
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
                    if myrank == 0 as ::core::ffi::c_int {
                        'port_c_scope_9823: {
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
                            fputs(
                                b"                                    \n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                fp1,
                            );
                            fclose(fp1);
                            if CGlobals::Spin_Dege != 0 {
                                'port_c_scope_10996: {
                                    strcpy(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                    );
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b".AtomMulP_Dege\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    fp1 = fopen(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    fputs(
                                        b"                                    \n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        fp1,
                                    );
                                    fclose(fp1);
                                }
                            }
                            'port_c_scope_9830: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_10928: {
                                        strcpy(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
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
                                                .offset(i1 as isize)
                                                as *mut ::core::ffi::c_char,
                                        );
                                        fp1 = fopen(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                            as *mut FILE;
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
                            'port_c_scope_9831: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_10858: {
                                        strcpy(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out
                                                as *mut ::core::ffi::c_char,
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
                                        )
                                            as *mut FILE;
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
                            'port_c_scope_9835: {
                                j = 0 as ::core::ffi::c_int;
                                while j < Data_size {
                                    'port_c_scope_10647: {
                                        Print_kxyzEig(
                                            &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                            *(*k_xyz_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                .offset(j as isize),
                                            *(*k_xyz_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                .offset(j as isize),
                                            *(*k_xyz_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                .offset(j as isize),
                                            *NBand_Cc.offset(j as isize),
                                            *EIGEN_MP.offset(
                                                (j * n2 + *NBand_Cc.offset(j as isize)) as isize,
                                            ),
                                        );
                                        fprintf(
                                            fp1,
                                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                        );
                                        'port_c_scope_10650: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < CGlobals::atomnum {
                                                'port_c_scope_10662: {
                                                    fprintf(
                                                        fp1,
                                                        b"%20.16f %20.16f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*MulP_Cc.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (j * (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                + i)
                                                                as isize,
                                                        ),
                                                        *(*MulP_Cc.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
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
                                                        *(*MulP_Cc.offset(
                                                            2 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(
                                                            (j * (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                + i)
                                                                as isize,
                                                        ),
                                                        *(*MulP_Cc.offset(
                                                            3 as ::core::ffi::c_int as isize,
                                                        ))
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
                            if CGlobals::Spin_Dege != 0 {
                                'port_c_scope_10376: {
                                    strcpy(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                    );
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b".AtomMulP_Dege\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    fp1 = fopen(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    'port_c_scope_10380: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < Data_size {
                                            'port_c_scope_10390: {
                                                if *NBand_Cc.offset(j as isize)
                                                    % 2 as ::core::ffi::c_int
                                                    == 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_10560: {
                                                        l2 = *NBand_Cc.offset(j as isize)
                                                            + 1 as ::core::ffi::c_int;
                                                    }
                                                } else if *NBand_Cc.offset(j as isize)
                                                    % 2 as ::core::ffi::c_int
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_10563: {
                                                        l2 = *NBand_Cc.offset(j as isize)
                                                            - 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_10564: {}
                                                }
                                                Print_kxyzEig(
                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                    *(*k_xyz_Cc
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    *(*k_xyz_Cc
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    *(*k_xyz_Cc
                                                        .offset(2 as ::core::ffi::c_int as isize))
                                                    .offset(j as isize),
                                                    l2,
                                                    *EIGEN_MP.offset((j * n2 + l2) as isize),
                                                );
                                                fprintf(
                                                    fp1,
                                                    b"%s\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                );
                                                'port_c_scope_10394: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < CGlobals::atomnum {
                                                        'port_c_scope_10406: {
                                                            fprintf(
                                                                fp1,
                                                                b"%10.6lf %10.6lf \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*MulP_Cc.offset(
                                                                    4 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                                *(*MulP_Cc.offset(
                                                                    5 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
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
                                                                *(*MulP_Cc.offset(
                                                                    6 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(
                                                                    (j * (CGlobals::atomnum
                                                                        + 1 as ::core::ffi::c_int)
                                                                        + i)
                                                                        as isize,
                                                                ),
                                                                *(*MulP_Cc.offset(
                                                                    7 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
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
                            }
                            'port_c_scope_9838: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_10113: {
                                        strcpy(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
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
                                                .offset(i1 as isize)
                                                as *mut ::core::ffi::c_char,
                                        );
                                        fp1 = fopen(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                            as *mut FILE;
                                        'port_c_scope_10118: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < Data_size {
                                                'port_c_scope_10128: {
                                                    Print_kxyzEig(
                                                        &raw mut Pdata_s
                                                            as *mut ::core::ffi::c_char,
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
                                                        *NBand_Cc.offset(j as isize),
                                                        *EIGEN_MP.offset(
                                                            (j * n2 + *NBand_Cc.offset(j as isize))
                                                                as isize,
                                                        ),
                                                    );
                                                    fprintf(
                                                        fp1,
                                                        b"%s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut Pdata_s
                                                            as *mut ::core::ffi::c_char,
                                                    );
                                                    'port_c_scope_10131: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::atomnum {
                                                            'port_c_scope_10143: {
                                                                fprintf(
                                                                    fp1,
                                                                    b"%20.16f %20.16f \0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    *(*(*OrbMulP_Cc.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(i1 as isize))
                                                                        .offset(
                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                        ),
                                                                    *(*(*OrbMulP_Cc.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(i1 as isize))
                                                                        .offset(
                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                        ),
                                                                );
                                                                fprintf(
                                                                    fp1,
                                                                    b"%20.16f %20.16f \0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    *(*(*OrbMulP_Cc.offset(2 as ::core::ffi::c_int as isize))
                                                                        .offset(i1 as isize))
                                                                        .offset(
                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) + i) as isize,
                                                                        ),
                                                                    *(*(*OrbMulP_Cc.offset(3 as ::core::ffi::c_int as isize))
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
                            'port_c_scope_9839: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_9843: {
                                        strcpy(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out
                                                as *mut ::core::ffi::c_char,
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
                                        )
                                            as *mut FILE;
                                        'port_c_scope_9848: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < Data_size {
                                                'port_c_scope_9858: {
                                                    Print_kxyzEig(
                                                        &raw mut Pdata_s
                                                            as *mut ::core::ffi::c_char,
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
                                                        *NBand_Cc.offset(j as isize),
                                                        *EIGEN_MP.offset(
                                                            (j * n2 + *NBand_Cc.offset(j as isize))
                                                                as isize,
                                                        ),
                                                    );
                                                    fprintf(
                                                        fp1,
                                                        b"%s\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut Pdata_s
                                                            as *mut ::core::ffi::c_char,
                                                    );
                                                    'port_c_scope_9861: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < CGlobals::atomnum {
                                                            'port_c_scope_9874: {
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
                        'port_c_scope_9523: {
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
                                Data_size,
                                CGlobals::atomnum,
                            );
                            fclose(fp1);
                            if CGlobals::Spin_Dege != 0 {
                                'port_c_scope_9713: {
                                    strcpy(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                    );
                                    strcat(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b".AtomMulP_Dege\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    fp1 = fopen(
                                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                                        b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                                    fprintf(
                                        fp1,
                                        b"%6d %4d\0" as *const u8 as *const ::core::ffi::c_char,
                                        Data_size,
                                        CGlobals::atomnum,
                                    );
                                    fclose(fp1);
                                }
                            }
                            'port_c_scope_9531: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_9631: {
                                        strcpy(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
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
                                                .offset(i1 as isize)
                                                as *mut ::core::ffi::c_char,
                                        );
                                        fp1 = fopen(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                            as *mut FILE;
                                        fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                                        fprintf(
                                            fp1,
                                            b"%6d %4d\0" as *const u8 as *const ::core::ffi::c_char,
                                            Data_size,
                                            CGlobals::atomnum,
                                        );
                                        fclose(fp1);
                                    }
                                    i1 += 1;
                                }
                            }
                            'port_c_scope_9532: {
                                i1 = 1 as ::core::ffi::c_int;
                                while i1 <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_9536: {
                                        strcpy(
                                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                                            &raw mut CGlobals::fname_out
                                                as *mut ::core::ffi::c_char,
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
                                            b"r+\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                            as *mut FILE;
                                        fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
                                        fprintf(
                                            fp1,
                                            b"%6d %4d\0" as *const u8 as *const ::core::ffi::c_char,
                                            Data_size,
                                            CGlobals::atomnum,
                                        );
                                        fclose(fp1);
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                    }
                    'port_c_scope_9104: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int {
                            'port_c_scope_9503: {
                                free(*k_xyz_Cc.offset(i as isize) as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(k_xyz_Cc as *mut ::core::ffi::c_void);
                    free(NBand_Cc as *mut ::core::ffi::c_void);
                    free(EIGEN_MP as *mut ::core::ffi::c_void);
                    'port_c_scope_9108: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_9453: {
                                if myrank == 0 as ::core::ffi::c_int {
                                    'port_c_scope_9456: {
                                        free(
                                            *MulP_Cc.offset(i as isize) as *mut ::core::ffi::c_void
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    free(MulP_Cc as *mut ::core::ffi::c_void);
                    'port_c_scope_9110: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_9386: {
                                'port_c_scope_9387: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_9402: {
                                            if myrank == 0 as ::core::ffi::c_int {
                                                'port_c_scope_9405: {
                                                    free(
                                                        *(*OrbMulP_Cc.offset(i as isize))
                                                            .offset(j as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                            }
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
                    'port_c_scope_9112: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_9319: {
                                'port_c_scope_9320: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_9335: {
                                            if myrank == 0 as ::core::ffi::c_int {
                                                'port_c_scope_9338: {
                                                    free(
                                                        *(*Orb2MulP_Cc.offset(i as isize))
                                                            .offset(j as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                            }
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
                    'port_c_scope_9114: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_9279: {
                                if *numK.offset(myrank as isize) > 0 as ::core::ffi::c_int {
                                    'port_c_scope_9282: {
                                        free(*MulP_CcDivision.offset(i as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    free(MulP_CcDivision as *mut ::core::ffi::c_void);
                    'port_c_scope_9116: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_9208: {
                                'port_c_scope_9209: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_9224: {
                                            if *numK.offset(myrank as isize)
                                                > 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_9227: {
                                                    free(
                                                        *(*OrbMulP_CcDivision.offset(i as isize))
                                                            .offset(j as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                                free(*OrbMulP_CcDivision.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(OrbMulP_CcDivision as *mut ::core::ffi::c_void);
                    'port_c_scope_9118: {
                        i = 0 as ::core::ffi::c_int;
                        while i < sizeMulP {
                            'port_c_scope_9130: {
                                'port_c_scope_9131: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                        'port_c_scope_9146: {
                                            if *numK.offset(myrank as isize)
                                                > 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_9149: {
                                                    free(
                                                        *(*Orb2MulP_CcDivision.offset(i as isize))
                                                            .offset(j as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                                free(*Orb2MulP_CcDivision.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(Orb2MulP_CcDivision as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_8847: {
                i = 0 as ::core::ffi::c_int;
                while i <= ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_9045: {
                        free(*OrbName.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(OrbName as *mut ::core::ffi::c_void);
            'port_c_scope_8849: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_9015: {
                        free(*An2Spe.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(An2Spe as *mut ::core::ffi::c_void);
            'port_c_scope_8851: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_8985: {
                        free(*ClaOrb.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(ClaOrb as *mut ::core::ffi::c_void);
            free(CGlobals::EIGEN as *mut ::core::ffi::c_void);
            'port_c_scope_8854: {
                i = 0 as ::core::ffi::c_int;
                while i < 4 as ::core::ffi::c_int {
                    'port_c_scope_8887: {
                        'port_c_scope_8888: {
                            l = 0 as ::core::ffi::c_int;
                            while l < CGlobals::l_cal {
                                'port_c_scope_8904: {
                                    'port_c_scope_8905: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= CGlobals::atomnum {
                                            'port_c_scope_8925: {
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
            #[cfg(not(SIGMAEK))]
            {
                free_scfout();
            }
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_8775: {
            printf(
                b"############ CALC TIME ####################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            dtime(&raw mut TEtime);
            printf(
                b"  Total Calculation Time:%10.6lf (s)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                TEtime - TStime,
            );
            printf(
                b"###########################################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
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
        pub(super) static mut fname_out: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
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
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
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
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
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
