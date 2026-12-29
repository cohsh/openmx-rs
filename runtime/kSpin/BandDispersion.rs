// Original source: source/BandDispersion.c (BandDispersion.o without -DSIGMAEK, BD.o with -DSIGMAEK).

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
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;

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
    fn BandDispersion();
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
    fn dtime(t: *mut ::core::ffi::c_double);
    fn name_Nband(
        fname1: *mut ::core::ffi::c_char,
        fname2: *mut ::core::ffi::c_char,
        l: ::core::ffi::c_int,
    );
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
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
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
pub unsafe extern "C" fn BandDispersion() -> ::core::ffi::c_int;
#[cfg(not(SIGMAEK))]
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut c: ::core::ffi::c_char = 0;
    let mut fname_BandAll: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_Band: [::core::ffi::c_char; 256] = [0; 256];
    let mut fname_MP: [::core::ffi::c_char; 256] = [0; 256];
    let mut Pdata_s: [::core::ffi::c_char; 256] = [0; 256];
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
    let mut id: ::core::ffi::c_int = 0;
    let mut Count_data: ::core::ffi::c_int = 0;
    let mut S_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut E_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T_knum: ::core::ffi::c_int = 0;
    let mut size_Tknum: ::core::ffi::c_int = 0;
    let mut namelen: ::core::ffi::c_int = 0;
    let mut num_procs: ::core::ffi::c_int = 0;
    let mut myrank: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_double = 0.;
    let mut k2: ::core::ffi::c_double = 0.;
    let mut k3: ::core::ffi::c_double = 0.;
    let mut k_xyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut EIGEN_Band: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut Stime: ::core::ffi::c_double = 0.;
    let mut Etime: ::core::ffi::c_double = 0.;
    let mut S2_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut E2_knum: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut T2_knum: ::core::ffi::c_int = 0;
    let mut line_k: ::core::ffi::c_double = 0.;
    let mut line_k_old: ::core::ffi::c_double = 0.;
    let mut line_Nk: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut MulP_Band: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut OrbMulP_Band: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_Band: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut MulP_BandDivision: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut OrbMulP_BandDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Orb2MulP_BandDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    #[cfg(not(SIGMAEK))]
    {
        CGlobals::mode = ::core::mem::transmute::<
            Option<unsafe extern "C" fn() -> ()>,
            Option<unsafe extern "C" fn() -> ::core::ffi::c_int>,
        >(Some(BandDispersion)) as kSpin;
    }
    #[cfg(SIGMAEK)]
    {
        CGlobals::mode = Some(BandDispersion as unsafe extern "C" fn() -> ::core::ffi::c_int);
    }
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut Re11: ::core::ffi::c_double = 0.;
    let mut Re22: ::core::ffi::c_double = 0.;
    let mut Re12: ::core::ffi::c_double = 0.;
    let mut Im12: ::core::ffi::c_double = 0.;
    let mut Nup: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ndw: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Ntheta: [::core::ffi::c_double; 2] = [0.; 2];
    let mut Nphi: [::core::ffi::c_double; 2] = [0.; 2];
    #[cfg(not(SIGMAEK))]
    {
        MPI_Init(&raw mut argc, &raw mut argv);
    }
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut num_procs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myrank);
    #[cfg(not(SIGMAEK))]
    {
        dtime(&raw mut TStime);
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
            'port_c_scope_17200: {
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
            'port_c_scope_17201: {
                if myrank == 0 as ::core::ffi::c_int {
                    printf(
                        b"Cannot open \"%s\" file.\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::fname as *mut ::core::ffi::c_char,
                    );
                }
                fflush(CGlobals::stdout);
                MPI_Finalize();
                return 0 as ::core::ffi::c_int;
            }
        }
    }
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
        'port_c_scope_17108: {
            d0 = CGlobals::E_Range[0 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[0 as ::core::ffi::c_int as usize] =
                CGlobals::E_Range[1 as ::core::ffi::c_int as usize];
            CGlobals::E_Range[1 as ::core::ffi::c_int as usize] = d0;
        }
    }
    input_int(
        b"Band.Nkpath\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Band_Nkpath,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_16680: {
            CGlobals::Band_N_perpath = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_16682: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    *CGlobals::Band_N_perpath.offset(i as isize) = 0 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            CGlobals::Band_kpath = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_16684: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_16960: {
                        let fresh0 = &raw mut *CGlobals::Band_kpath.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_16962: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_16966: {
                                    let fresh1 = &raw mut *(*CGlobals::Band_kpath
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_16968: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 4 as ::core::ffi::c_int {
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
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
            CGlobals::Band_kname = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_char;
            'port_c_scope_16686: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_16885: {
                        let fresh2 = &raw mut *CGlobals::Band_kname.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_char;
                        'port_c_scope_16887: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_16891: {
                                    let fresh3 = &raw mut *(*CGlobals::Band_kname
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh3 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                            .wrapping_mul(16 as size_t),
                                    )
                                        as *mut ::core::ffi::c_char;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fp = input_find(b"<Band.kpath\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_16689: {
                    'port_c_scope_16715: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Band_Nkpath {
                            'port_c_scope_16752: {
                                fscanf(
                                    fp,
                                    b"%d %lf %lf %lf %lf %lf %lf %s %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::Band_N_perpath.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Band.kpath>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_16718: {
                            if myrank == 0 as ::core::ffi::c_int {
                                PRINTFF!(
                                    b"Format error near Band.kpath>\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                            return -(1 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_16690: {
                    if myrank == 0 as ::core::ffi::c_int {
                        PRINTFF!(
                            b"<Band.kpath is necessary.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    return -(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    input_close();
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
        'port_c_scope_16630: {
            PRINTFF!(
                b"Error: \"BandDispersion\" is available only for non-collinear cases.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            #[cfg(not(SIGMAEK))]
            {
                MPI_Finalize();
            }
            return 0 as ::core::ffi::c_int;
        }
    }
    CGlobals::TNO_MAX = 0 as ::core::ffi::c_int;
    'port_c_scope_8771: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16598: {
                if CGlobals::TNO_MAX < *CGlobals::Total_NumOrbs.offset(i as isize) {
                    CGlobals::TNO_MAX = *CGlobals::Total_NumOrbs.offset(i as isize);
                }
            }
            i += 1;
        }
    }
    CGlobals::An2Spe = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_8773: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16555: {
                let fresh4 = &raw mut *CGlobals::An2Spe.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(asize10 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    CGlobals::ClaOrb = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_8775: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16486: {
                let fresh5 = &raw mut *CGlobals::ClaOrb.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul((CGlobals::TNO_MAX + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_16488: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::TNO_MAX {
                        *(*CGlobals::ClaOrb.offset(i as isize)).offset(j as isize) =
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
        'port_c_scope_16448: {
            Classify_OrbNum(CGlobals::ClaOrb, CGlobals::An2Spe, 1 as ::core::ffi::c_int);
        }
    } else {
        'port_c_scope_16449: {
            Classify_OrbNum(CGlobals::ClaOrb, CGlobals::An2Spe, 0 as ::core::ffi::c_int);
        }
    }
    CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    'port_c_scope_8779: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_16386: {
                'port_c_scope_16387: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::TNO_MAX {
                        'port_c_scope_16391: {
                            if CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                                < *(*CGlobals::ClaOrb.offset(i as isize)).offset(j as isize)
                            {
                                CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] =
                                    *(*CGlobals::ClaOrb.offset(i as isize)).offset(j as isize);
                            }
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    CGlobals::OrbSym[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        's' as i32 as ::core::ffi::c_char;
    CGlobals::OrbSym[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        '\0' as i32 as ::core::ffi::c_char;
    CGlobals::OrbName = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t).wrapping_mul(
            (CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_8784: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
            'port_c_scope_15937: {
                let fresh6 = &raw mut *CGlobals::OrbName.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(3 as size_t),
                ) as *mut ::core::ffi::c_char;
                if i == 0 as ::core::ffi::c_int {
                    'port_c_scope_15941: {
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            's' as i32 as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize) = (1 as ::core::ffi::c_int
                            + 48 as ::core::ffi::c_int)
                            as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize) =
                            '\0' as i32 as ::core::ffi::c_char;
                    }
                } else if i > 0 as ::core::ffi::c_int && i < 4 as ::core::ffi::c_int {
                    'port_c_scope_15944: {
                        if CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                            < 1 as ::core::ffi::c_int
                        {
                            'port_c_scope_16229: {
                                CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] =
                                    1 as ::core::ffi::c_int;
                                CGlobals::OrbSym[1 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    'p' as i32 as ::core::ffi::c_char;
                                CGlobals::OrbSym[1 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        }
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            'p' as i32 as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize) =
                            (i + 0 as ::core::ffi::c_int + 48 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize) =
                            '\0' as i32 as ::core::ffi::c_char;
                    }
                } else if i > 3 as ::core::ffi::c_int && i < 9 as ::core::ffi::c_int {
                    'port_c_scope_15947: {
                        if CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                            < 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_16140: {
                                CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] =
                                    2 as ::core::ffi::c_int;
                                CGlobals::OrbSym[2 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    'd' as i32 as ::core::ffi::c_char;
                                CGlobals::OrbSym[2 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        }
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            'd' as i32 as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize) =
                            (i - 3 as ::core::ffi::c_int + 48 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize) =
                            '\0' as i32 as ::core::ffi::c_char;
                    }
                } else if i > 8 as ::core::ffi::c_int && i < 16 as ::core::ffi::c_int {
                    'port_c_scope_15950: {
                        if CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                            < 3 as ::core::ffi::c_int
                        {
                            'port_c_scope_16051: {
                                CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] =
                                    3 as ::core::ffi::c_int;
                                CGlobals::OrbSym[3 as ::core::ffi::c_int as usize]
                                    [0 as ::core::ffi::c_int as usize] =
                                    'f' as i32 as ::core::ffi::c_char;
                                CGlobals::OrbSym[3 as ::core::ffi::c_int as usize]
                                    [1 as ::core::ffi::c_int as usize] =
                                    '\0' as i32 as ::core::ffi::c_char;
                            }
                        }
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            'f' as i32 as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize) =
                            (i - 8 as ::core::ffi::c_int + 48 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize) =
                            '\0' as i32 as ::core::ffi::c_char;
                    }
                } else {
                    'port_c_scope_15951: {
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            ((i - 15 as ::core::ffi::c_int) / 10 as ::core::ffi::c_int
                                + 48 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize) =
                            ((i - 15 as ::core::ffi::c_int) % 10 as ::core::ffi::c_int
                                + 48 as ::core::ffi::c_int)
                                as ::core::ffi::c_char;
                        *(*CGlobals::OrbName.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize) =
                            '\0' as i32 as ::core::ffi::c_char;
                    }
                }
            }
            i += 1;
        }
    }
    line_Nk = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    *line_Nk.offset(0 as ::core::ffi::c_int as isize) =
        0 as ::core::ffi::c_int as ::core::ffi::c_double;
    'port_c_scope_8787: {
        i = 1 as ::core::ffi::c_int;
        while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_15689: {
                *line_Nk.offset(i as isize) = kgrid_dist(
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(1 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(2 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(1 as ::core::ffi::c_int as isize))
                    .offset(3 as ::core::ffi::c_int as isize),
                    *(*(*CGlobals::Band_kpath.offset(i as isize))
                        .offset(2 as ::core::ffi::c_int as isize))
                    .offset(3 as ::core::ffi::c_int as isize),
                ) + *line_Nk
                    .offset((i - 1 as ::core::ffi::c_int) as isize);
                if myrank == 0 as ::core::ffi::c_int {
                    PRINTFF!(
                        b"line_Nk[%d]:%10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        *line_Nk.offset(i as isize),
                    );
                }
                if myrank == 0 as ::core::ffi::c_int {
                    PRINTFF!(
                        b"(%9.6f, %9.6f, %9.6f ) -> (%9.6f, %9.6f, %9.6f )\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize),
                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize),
                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize),
                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize),
                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize),
                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize),
                    );
                }
            }
            i += 1;
        }
    }
    k = 1 as ::core::ffi::c_int;
    'port_c_scope_8789: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_15665: {
                k += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    n = k - 1 as ::core::ffi::c_int;
    n2 = 2 as ::core::ffi::c_int * k + 2 as ::core::ffi::c_int;
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_15554: {
            PRINTFF!(
                b"########### ORBITAL DATA ##################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            PRINTFF!(
                b"ClaOrb_MAX[0]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize],
            );
            PRINTFF!(
                b"ClaOrb_MAX[1]:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize],
            );
            PRINTFF!(
                b"Total Band (2*n):%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                n2 - 4 as ::core::ffi::c_int,
            );
            PRINTFF!(
                b"###########################################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    S_knum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num_procs as size_t),
    ) as *mut ::core::ffi::c_int;
    E_knum = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(num_procs as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::EIGEN = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n2 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_8796: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            *CGlobals::EIGEN.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_9562: {
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_14802: {
                    PRINTFF!(
                        b"Band.Nkpath: %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::Band_Nkpath,
                    );
                    'port_c_scope_14804: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Band_Nkpath {
                            'port_c_scope_15358: {
                                PRINTFF!(b"%d (%9.6f, %9.6f, %9.6f ) >>> (%9.6f, %9.6f, %9.6f ) %s %s\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        *CGlobals::Band_N_perpath.offset(i as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(3 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(3 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Band_kname.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Band_kname.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),);
                            }
                            i += 1;
                        }
                    }
                    strcpy(
                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                    );
                    strcat(
                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                        b".AMulPBand\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fp1 = fopen(
                        &raw mut fname_MP as *mut ::core::ffi::c_char,
                        b"w\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    fputs(
                        b"                                                                \0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"                                                                \0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"                                                            \0"
                            as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fclose(fp1);
                    'port_c_scope_14812: {
                        i1 = 0 as ::core::ffi::c_int;
                        while i1 <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                            'port_c_scope_15221: {
                                strcpy(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b".AMulPBand_\0" as *const u8 as *const ::core::ffi::c_char,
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
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fputs(
                                    b"                                                                \0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"                                                                \0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"                                                            \0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fclose(fp1);
                            }
                            i1 += 1;
                        }
                    }
                    'port_c_scope_14813: {
                        i1 = 1 as ::core::ffi::c_int;
                        while i1 <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                            'port_c_scope_15133: {
                                strcpy(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b".AMulPBand_\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    *CGlobals::OrbName.offset(i1 as isize),
                                );
                                fp1 = fopen(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                fputs(
                                    b"                                                                \0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"                                                                \0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fputs(
                                    b"                                                            \0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    fp1,
                                );
                                fclose(fp1);
                            }
                            i1 += 1;
                        }
                    }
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
                        b"set nokey\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set zeroaxis\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set mytics 5\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set grid\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fputs(
                        b"set ylabel 'E-E_F (eV)'\n\0" as *const u8 as *const ::core::ffi::c_char,
                        fp1,
                    );
                    fprintf(
                        fp1,
                        b"set xrange [%f:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *line_Nk.offset(0 as ::core::ffi::c_int as isize),
                        *line_Nk.offset(CGlobals::Band_Nkpath as isize),
                    );
                    fprintf(
                        fp1,
                        b"set yrange [%f:%f]\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::E_Range[0 as ::core::ffi::c_int as usize],
                        CGlobals::E_Range[1 as ::core::ffi::c_int as usize],
                    );
                    'port_c_scope_14828: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Band_Nkpath {
                            'port_c_scope_14849: {
                                if i == 1 as ::core::ffi::c_int {
                                    'port_c_scope_14972: {
                                        fprintf(
                                            fp1,
                                            b"set xtics ('%s' %f\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*CGlobals::Band_kname.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            *line_Nk.offset((i - 1 as ::core::ffi::c_int) as isize),
                                        );
                                    }
                                }
                                if i == CGlobals::Band_Nkpath {
                                    'port_c_scope_14853: {
                                        fprintf(
                                            fp1,
                                            b", '%s' %f)\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*CGlobals::Band_kname.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                            *line_Nk.offset(i as isize),
                                        );
                                    }
                                } else if strcmp(
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Band_kname
                                        .offset((i + 1 as ::core::ffi::c_int) as isize))
                                    .offset(1 as ::core::ffi::c_int as isize),
                                ) == 0
                                {
                                    'port_c_scope_14856: {
                                        fprintf(
                                            fp1,
                                            b", '%s' %f\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*CGlobals::Band_kname
                                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                            *line_Nk.offset(i as isize),
                                        );
                                    }
                                } else {
                                    'port_c_scope_14857: {
                                        fprintf(
                                            fp1,
                                            b", '%s, %s' %f\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*CGlobals::Band_kname.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                            *(*CGlobals::Band_kname
                                                .offset((i + 1 as ::core::ffi::c_int) as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                            *line_Nk.offset(i as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    fprintf(
                        fp1,
                        b"plot '%s.BAND' with lines notitle linewidth linewidth\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                    );
                    fclose(fp1);
                }
            }
            Count_data = 0 as ::core::ffi::c_int;
            'port_c_scope_9565: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::Band_Nkpath {
                    'port_c_scope_9569: {
                        size_Tknum =
                            *CGlobals::Band_N_perpath.offset(i as isize) + 1 as ::core::ffi::c_int;
                        k_xyz = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9572: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                let fresh7 = &raw mut *k_xyz.offset(j as isize);
                                *fresh7 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (size_Tknum + 1 as ::core::ffi::c_int) as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                j += 1;
                            }
                        }
                        EIGEN_Band = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    ((size_Tknum + 1 as ::core::ffi::c_int) * n2) as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_9574: {
                            j = 0 as ::core::ffi::c_int;
                            while j < (size_Tknum + 1 as ::core::ffi::c_int) * n2 {
                                *EIGEN_Band.offset(j as isize) = 0.0f64;
                                j += 1;
                            }
                        }
                        T_knum = size_Tknum;
                        'port_c_scope_9576: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_14542: {
                                    if T_knum <= j {
                                        'port_c_scope_14545: {
                                            *S_knum.offset(j as isize) =
                                                -(10 as ::core::ffi::c_int);
                                            *E_knum.offset(j as isize) =
                                                -(100 as ::core::ffi::c_int);
                                        }
                                    } else if T_knum <= num_procs {
                                        'port_c_scope_14548: {
                                            *S_knum.offset(j as isize) = j;
                                            *E_knum.offset(j as isize) = j;
                                        }
                                    } else {
                                        'port_c_scope_14549: {
                                            d0 = T_knum as ::core::ffi::c_double
                                                / num_procs as ::core::ffi::c_double;
                                            *S_knum.offset(j as isize) =
                                                (j as ::core::ffi::c_double * (d0 + 0.0001f64))
                                                    as ::core::ffi::c_int;
                                            *E_knum.offset(j as isize) = ((j + 1
                                                as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                                * (d0 + 0.0001f64))
                                                as ::core::ffi::c_int
                                                - 1 as ::core::ffi::c_int;
                                            if j == num_procs - 1 as ::core::ffi::c_int {
                                                *E_knum.offset(j as isize) =
                                                    T_knum - 1 as ::core::ffi::c_int;
                                            }
                                            if *E_knum.offset(j as isize) < 0 as ::core::ffi::c_int
                                            {
                                                *E_knum.offset(j as isize) =
                                                    0 as ::core::ffi::c_int;
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        let mut numK: *mut ::core::ffi::c_int = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(num_procs as size_t),
                        )
                            as *mut ::core::ffi::c_int;
                        'port_c_scope_9578: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_14490: {
                                    *numK.offset(j as isize) = *E_knum.offset(j as isize)
                                        - *S_knum.offset(j as isize)
                                        + 1 as ::core::ffi::c_int;
                                    if *numK.offset(j as isize) <= 0 as ::core::ffi::c_int {
                                        'port_c_scope_14494: {
                                            *numK.offset(j as isize) = 0 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        'port_c_scope_9579: {
                            j = *S_knum.offset(myrank as isize);
                            while j <= *E_knum.offset(myrank as isize) {
                                'port_c_scope_14193: {
                                    id = 1 as ::core::ffi::c_int;
                                    k1 = *(*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * j as ::core::ffi::c_double
                                            / *CGlobals::Band_N_perpath.offset(i as isize)
                                                as ::core::ffi::c_double
                                        + Shift_K_Point;
                                    id = 2 as ::core::ffi::c_int;
                                    k2 = *(*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * j as ::core::ffi::c_double
                                            / *CGlobals::Band_N_perpath.offset(i as isize)
                                                as ::core::ffi::c_double
                                        - Shift_K_Point;
                                    id = 3 as ::core::ffi::c_int;
                                    k3 = *(*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(id as isize)
                                        + (*(*(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(id as isize)
                                            - *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(id as isize))
                                            * j as ::core::ffi::c_double
                                            / *CGlobals::Band_N_perpath.offset(i as isize)
                                                as ::core::ffi::c_double
                                        + 2.0f64 * Shift_K_Point;
                                    *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize) = k1;
                                    *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize) = k2;
                                    *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize) = k3;
                                    EigenValue_Problem(k1, k2, k3, 0 as ::core::ffi::c_int);
                                    'port_c_scope_14204: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_14208: {
                                                *EIGEN_Band.offset((j * n2 + l) as isize) =
                                                    *CGlobals::EIGEN.offset(l as isize);
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        'port_c_scope_9580: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_13977: {
                                    if *S_knum.offset(j as isize) >= 0 as ::core::ffi::c_int {
                                        'port_c_scope_14147: {
                                            k = *S_knum.offset(j as isize);
                                            l = *numK.offset(j as isize);
                                        }
                                    } else {
                                        'port_c_scope_14148: {
                                            k = 0 as ::core::ffi::c_int;
                                            l = 0 as ::core::ffi::c_int;
                                        }
                                    }
                                    MPI_Bcast(
                                        (*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(k as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                    MPI_Bcast(
                                        (*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(k as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                    MPI_Bcast(
                                        (*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(k as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                    if *S_knum.offset(j as isize) >= 0 as ::core::ffi::c_int {
                                        'port_c_scope_14012: {
                                            k = *S_knum.offset(j as isize) * n2;
                                            l = *numK.offset(j as isize) * n2;
                                        }
                                    } else {
                                        'port_c_scope_14013: {
                                            k = 0 as ::core::ffi::c_int;
                                            l = 0 as ::core::ffi::c_int;
                                        }
                                    }
                                    MPI_Bcast(
                                        EIGEN_Band.offset(k as isize) as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                }
                                j += 1;
                            }
                        }
                        id = 0 as ::core::ffi::c_int;
                        'port_c_scope_9582: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_13872: {
                                    'port_c_scope_13873: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < size_Tknum {
                                            'port_c_scope_13877: {
                                                if (CGlobals::E_Range
                                                    [1 as ::core::ffi::c_int as usize]
                                                    - *EIGEN_Band.offset((j * n2 + l) as isize))
                                                    * (CGlobals::E_Range
                                                        [0 as ::core::ffi::c_int as usize]
                                                        - *EIGEN_Band.offset((j * n2 + l) as isize))
                                                    <= 0 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double
                                                {
                                                    'port_c_scope_13880: {
                                                        if id == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_13883: {
                                                                CGlobals::l_min = l;
                                                                CGlobals::l_max = l;
                                                                id = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else if id == 1 as ::core::ffi::c_int {
                                                            'port_c_scope_13886: {
                                                                CGlobals::l_max = l;
                                                            }
                                                        }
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
                        if id == 0 as ::core::ffi::c_int {
                            'port_c_scope_13842: {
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
                        CGlobals::l_cal =
                            CGlobals::l_max - CGlobals::l_min + 1 as ::core::ffi::c_int;
                        if CGlobals::l_cal < 1 as ::core::ffi::c_int {
                            CGlobals::l_cal = 1 as ::core::ffi::c_int;
                        }
                        if myrank == 0 as ::core::ffi::c_int {
                            PRINTFF!(
                                b"l_min:%4d   l_max:%4d   l_cal:%4d \n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::l_min,
                                CGlobals::l_max,
                                CGlobals::l_cal,
                            );
                        }
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_13298: {
                                strcpy(
                                    &raw mut fname_BandAll as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_BandAll as *mut ::core::ffi::c_char,
                                    b".BAND\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                if i > 1 as ::core::ffi::c_int {
                                    'port_c_scope_13752: {
                                        fp1 = fopen(
                                            &raw mut fname_BandAll as *mut ::core::ffi::c_char,
                                            b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                            as *mut FILE;
                                    }
                                } else {
                                    'port_c_scope_13753: {
                                        fp1 = fopen(
                                            &raw mut fname_BandAll as *mut ::core::ffi::c_char,
                                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                        )
                                            as *mut FILE;
                                    }
                                }
                                'port_c_scope_13302: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_13618: {
                                            'port_c_scope_13619: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < size_Tknum {
                                                    'port_c_scope_13631: {
                                                        line_k = *line_Nk.offset(
                                                            (i - 1 as ::core::ffi::c_int) as isize,
                                                        ) + kgrid_dist(
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"%18.15f %18.15f\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            line_k,
                                                            *EIGEN_Band
                                                                .offset((j * n2 + l) as isize),
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            fprintf(
                                                fp1,
                                                b"\n\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                        l += 1;
                                    }
                                }
                                fclose(fp1);
                                'port_c_scope_13304: {
                                    l = CGlobals::l_min;
                                    while l <= CGlobals::l_max {
                                        'port_c_scope_13373: {
                                            strcpy(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            name_Nband(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                b".Band\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                l,
                                            );
                                            name_Nband(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                b"_\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                i,
                                            );
                                            PRINTFF!(
                                                b"%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                            );
                                            fp1 = fopen(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            'port_c_scope_13379: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < size_Tknum {
                                                    'port_c_scope_13389: {
                                                        line_k = *line_Nk.offset(
                                                            (i - 1 as ::core::ffi::c_int) as isize,
                                                        ) + kgrid_dist(
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                        );
                                                        if (CGlobals::E_Range
                                                            [1 as ::core::ffi::c_int as usize]
                                                            - *EIGEN_Band
                                                                .offset((j * n2 + l) as isize))
                                                            * (CGlobals::E_Range
                                                                [0 as ::core::ffi::c_int as usize]
                                                                - *EIGEN_Band
                                                                    .offset((j * n2 + l) as isize))
                                                            <= 0 as ::core::ffi::c_int
                                                                as ::core::ffi::c_double
                                                        {
                                                            'port_c_scope_13393: {
                                                                fprintf(
                                                                    fp1,
                                                                    b"%18.15f %18.15lf\n\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    line_k,
                                                                    *EIGEN_Band.offset((j * n2 + l) as isize),
                                                                );
                                                            }
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            fclose(fp1);
                                        }
                                        l += 1;
                                    }
                                }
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
                                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                'port_c_scope_13309: {
                                    l = CGlobals::l_min;
                                    while l <= CGlobals::l_max {
                                        'port_c_scope_13319: {
                                            fprintf(
                                                fp1,
                                                b"#replot '%s.Band%d_%d' with lines notitle linewidth linewidth\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                                l,
                                                i,
                                            );
                                        }
                                        l += 1;
                                    }
                                }
                                fclose(fp1);
                            }
                        }
                        CGlobals::Data_MulP = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9589: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < 4 as ::core::ffi::c_int {
                                'port_c_scope_13155: {
                                    let fresh8 = &raw mut *CGlobals::Data_MulP.offset(i1 as isize);
                                    *fresh8 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::l_cal as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_13157: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l < CGlobals::l_cal {
                                            'port_c_scope_13161: {
                                                let fresh9 = &raw mut *(*CGlobals::Data_MulP
                                                    .offset(i1 as isize))
                                                .offset(l as isize);
                                                *fresh9 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (CGlobals::atomnum
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_13163: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= CGlobals::atomnum {
                                                        'port_c_scope_13167: {
                                                            let fresh10 =
                                                                &raw mut *(*(*CGlobals::Data_MulP
                                                                    .offset(i1 as isize))
                                                                .offset(l as isize))
                                                                .offset(j as isize);
                                                            *fresh10 = malloc(
                                                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                    .wrapping_mul((CGlobals::TNO_MAX + 1 as ::core::ffi::c_int) as size_t),
                                                            ) as *mut ::core::ffi::c_double;
                                                            'port_c_scope_13169: {
                                                                k = 0 as ::core::ffi::c_int;
                                                                while k <= CGlobals::TNO_MAX {
                                                                    *(*(*(*CGlobals::Data_MulP
                                                                        .offset(i1 as isize))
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
                        MulP_Band = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_13060: {
                                'port_c_scope_13061: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_13065: {
                                            let fresh11 = &raw mut *MulP_Band.offset(j as isize);
                                            *fresh11 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        ((CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            * (size_Tknum
                                                                + 1 as ::core::ffi::c_int)
                                                            * CGlobals::l_cal)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                            'port_c_scope_13067: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k
                                                    < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                        * (size_Tknum + 1 as ::core::ffi::c_int)
                                                        * CGlobals::l_cal
                                                {
                                                    *(*MulP_Band.offset(j as isize))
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
                        OrbMulP_Band = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9593: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_12923: {
                                    let fresh12 = &raw mut *OrbMulP_Band.offset(j as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::ClaOrb_MAX
                                                    [0 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    if myrank == 0 as ::core::ffi::c_int {
                                        'port_c_scope_12927: {
                                            'port_c_scope_12928: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [0 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_12932: {
                                                        let fresh13 = &raw mut *(*OrbMulP_Band
                                                            .offset(j as isize))
                                                        .offset(j1 as isize);
                                                        *fresh13 = malloc(
                                                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                .wrapping_mul(
                                                                    ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                        * (size_Tknum + 1 as ::core::ffi::c_int) * CGlobals::l_cal) as size_t,
                                                                ),
                                                        ) as *mut ::core::ffi::c_double;
                                                        'port_c_scope_12934: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k
                                                                < (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (size_Tknum
                                                                        + 1 as ::core::ffi::c_int)
                                                                    * CGlobals::l_cal
                                                            {
                                                                *(*(*OrbMulP_Band
                                                                    .offset(j as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k as isize) = 0.0f64;
                                                                k += 1;
                                                            }
                                                        }
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        Orb2MulP_Band = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9595: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_12784: {
                                    let fresh14 = &raw mut *Orb2MulP_Band.offset(j as isize);
                                    *fresh14 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::ClaOrb_MAX
                                                    [1 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    if myrank == 0 as ::core::ffi::c_int {
                                        'port_c_scope_12788: {
                                            'port_c_scope_12789: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [1 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_12793: {
                                                        let fresh15 = &raw mut *(*Orb2MulP_Band
                                                            .offset(j as isize))
                                                        .offset(j1 as isize);
                                                        *fresh15 = malloc(
                                                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                .wrapping_mul(
                                                                    ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                        * (size_Tknum + 1 as ::core::ffi::c_int) * CGlobals::l_cal) as size_t,
                                                                ),
                                                        ) as *mut ::core::ffi::c_double;
                                                        'port_c_scope_12795: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k
                                                                < (CGlobals::atomnum
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (size_Tknum
                                                                        + 1 as ::core::ffi::c_int)
                                                                    * CGlobals::l_cal
                                                            {
                                                                *(*(*Orb2MulP_Band
                                                                    .offset(j as isize))
                                                                .offset(j1 as isize))
                                                                .offset(k as isize) = 0.0f64;
                                                                k += 1;
                                                            }
                                                        }
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        MulP_BandDivision = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9597: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_12695: {
                                    let fresh16 = &raw mut *MulP_BandDivision.offset(j as isize);
                                    *fresh16 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    * *numK.offset(myrank as isize)
                                                    * CGlobals::l_cal)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_12697: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k
                                            < (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                * *numK.offset(myrank as isize)
                                                * CGlobals::l_cal
                                        {
                                            *(*MulP_BandDivision.offset(j as isize))
                                                .offset(k as isize) = 0.0f64;
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        OrbMulP_BandDivision = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9599: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_12560: {
                                    let fresh17 = &raw mut *OrbMulP_BandDivision.offset(j as isize);
                                    *fresh17 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::ClaOrb_MAX
                                                    [0 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12562: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1
                                            <= CGlobals::ClaOrb_MAX
                                                [0 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_12566: {
                                                let fresh18 = &raw mut *(*OrbMulP_BandDivision
                                                    .offset(j as isize))
                                                .offset(j1 as isize);
                                                *fresh18 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                * *numK.offset(myrank as isize) * CGlobals::l_cal) as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_12568: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k
                                                        < (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            * *numK.offset(myrank as isize)
                                                            * CGlobals::l_cal
                                                    {
                                                        *(*(*OrbMulP_BandDivision
                                                            .offset(j as isize))
                                                        .offset(j1 as isize))
                                                        .offset(k as isize) = 0.0f64;
                                                        k += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        Orb2MulP_BandDivision = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9601: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_12425: {
                                    let fresh19 =
                                        &raw mut *Orb2MulP_BandDivision.offset(j as isize);
                                    *fresh19 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::ClaOrb_MAX
                                                    [1 as ::core::ffi::c_int as usize]
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12427: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1
                                            <= CGlobals::ClaOrb_MAX
                                                [1 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_12431: {
                                                let fresh20 = &raw mut *(*Orb2MulP_BandDivision
                                                    .offset(j as isize))
                                                .offset(j1 as isize);
                                                *fresh20 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                * *numK.offset(myrank as isize) * CGlobals::l_cal) as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_12433: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k
                                                        < (CGlobals::atomnum
                                                            + 1 as ::core::ffi::c_int)
                                                            * *numK.offset(myrank as isize)
                                                            * CGlobals::l_cal
                                                    {
                                                        *(*(*Orb2MulP_BandDivision
                                                            .offset(j as isize))
                                                        .offset(j1 as isize))
                                                        .offset(k as isize) = 0.0f64;
                                                        k += 1;
                                                    }
                                                }
                                            }
                                            j1 += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        'port_c_scope_9602: {
                            j = *S_knum.offset(myrank as isize);
                            while j <= *E_knum.offset(myrank as isize) {
                                'port_c_scope_11794: {
                                    EigenValue_Problem(
                                        *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(j as isize),
                                        *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(j as isize),
                                        *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(j as isize),
                                        1 as ::core::ffi::c_int,
                                    );
                                    'port_c_scope_11796: {
                                        l = CGlobals::l_min;
                                        while l <= CGlobals::l_max {
                                            'port_c_scope_11800: {
                                                'port_c_scope_11801: {
                                                    i2 = 0 as ::core::ffi::c_int;
                                                    while i2 < CGlobals::atomnum {
                                                        'port_c_scope_11805: {
                                                            'port_c_scope_11806: {
                                                                j1 = 0 as ::core::ffi::c_int;
                                                                while j1 < 4 as ::core::ffi::c_int {
                                                                    'port_c_scope_11810: {
                                                                        'port_c_scope_11811: {
                                                                            i1 = 0 as ::core::ffi::c_int;
                                                                            while i1
                                                                                < *CGlobals::Total_NumOrbs
                                                                                    .offset((i2 + 1 as ::core::ffi::c_int) as isize)
                                                                            {
                                                                                'port_c_scope_11815: {
                                                                                    *(*MulP_BandDivision.offset(j1 as isize))
                                                                                        .offset(
                                                                                            ((j - *S_knum.offset(myrank as isize))
                                                                                                * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + i2 * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        )
                                                                                        += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset(i1 as isize);
                                                                                    *(*(*Orb2MulP_BandDivision.offset(j1 as isize))
                                                                                        .offset(
                                                                                            *(*CGlobals::ClaOrb.offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                                .offset(i1 as isize) as isize,
                                                                                        ))
                                                                                        .offset(
                                                                                            ((j - *S_knum.offset(myrank as isize))
                                                                                                * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + i2 * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        )
                                                                                        += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                            .offset((l - CGlobals::l_min) as isize))
                                                                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset(i1 as isize);
                                                                                    if *(*CGlobals::ClaOrb
                                                                                        .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize) == 0 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_11820: {
                                                                                            *(*(*OrbMulP_BandDivision.offset(j1 as isize))
                                                                                                .offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(
                                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + i2 * CGlobals::l_cal
                                                                                                        + (l - CGlobals::l_min)) as isize,
                                                                                                )
                                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                                    .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                                    .offset(i1 as isize);
                                                                                        }
                                                                                    } else if *(*CGlobals::ClaOrb
                                                                                        .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize) >= 1 as ::core::ffi::c_int
                                                                                        && *(*CGlobals::ClaOrb
                                                                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset(i1 as isize) <= 3 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_11823: {
                                                                                            *(*(*OrbMulP_BandDivision.offset(j1 as isize))
                                                                                                .offset(1 as ::core::ffi::c_int as isize))
                                                                                                .offset(
                                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + i2 * CGlobals::l_cal
                                                                                                        + (l - CGlobals::l_min)) as isize,
                                                                                                )
                                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                                    .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                                    .offset(i1 as isize);
                                                                                        }
                                                                                    } else if *(*CGlobals::ClaOrb
                                                                                        .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize) >= 4 as ::core::ffi::c_int
                                                                                        && *(*CGlobals::ClaOrb
                                                                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset(i1 as isize) <= 8 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_11826: {
                                                                                            *(*(*OrbMulP_BandDivision.offset(j1 as isize))
                                                                                                .offset(2 as ::core::ffi::c_int as isize))
                                                                                                .offset(
                                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + i2 * CGlobals::l_cal
                                                                                                        + (l - CGlobals::l_min)) as isize,
                                                                                                )
                                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                                    .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                                    .offset(i1 as isize);
                                                                                        }
                                                                                    } else if *(*CGlobals::ClaOrb
                                                                                        .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                        .offset(i1 as isize) >= 9 as ::core::ffi::c_int
                                                                                        && *(*CGlobals::ClaOrb
                                                                                            .offset((i2 + 1 as ::core::ffi::c_int) as isize))
                                                                                            .offset(i1 as isize) <= 15 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_11829: {
                                                                                            *(*(*OrbMulP_BandDivision.offset(j1 as isize))
                                                                                                .offset(3 as ::core::ffi::c_int as isize))
                                                                                                .offset(
                                                                                                    ((j - *S_knum.offset(myrank as isize))
                                                                                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + i2 * CGlobals::l_cal
                                                                                                        + (l - CGlobals::l_min)) as isize,
                                                                                                )
                                                                                                += *(*(*(*CGlobals::Data_MulP.offset(j1 as isize))
                                                                                                    .offset((l - CGlobals::l_min) as isize))
                                                                                                    .offset((i2 + 1 as ::core::ffi::c_int) as isize))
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
                                                        i2 += 1;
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
                        'port_c_scope_9603: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_11565: {
                                    l = *E_knum.offset(j as isize) - *S_knum.offset(j as isize)
                                        + 1 as ::core::ffi::c_int;
                                    if l < 0 as ::core::ffi::c_int {
                                        'port_c_scope_11744: {
                                            l = 0 as ::core::ffi::c_int;
                                            k = 0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_11745: {
                                            k = *S_knum.offset(j as isize);
                                        }
                                    }
                                    MPI_Bcast(
                                        (*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(k as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                    MPI_Bcast(
                                        (*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(k as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                    MPI_Bcast(
                                        (*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(k as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                    l = (*E_knum.offset(j as isize) - *S_knum.offset(j as isize)
                                        + 1 as ::core::ffi::c_int)
                                        * n2;
                                    if l < 0 as ::core::ffi::c_int {
                                        'port_c_scope_11604: {
                                            l = 0 as ::core::ffi::c_int;
                                            k = 0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_11605: {
                                            k = *S_knum.offset(j as isize) * n2;
                                        }
                                    }
                                    MPI_Bcast(
                                        EIGEN_Band.offset(k as isize) as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        l,
                                        MPI_DOUBLE,
                                        j,
                                        MPI_COMM_WORLD,
                                    );
                                }
                                j += 1;
                            }
                        }
                        let mut recvCount: *mut ::core::ffi::c_int = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(num_procs as size_t),
                        )
                            as *mut ::core::ffi::c_int;
                        let mut displs: *mut ::core::ffi::c_int = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(num_procs as size_t),
                        )
                            as *mut ::core::ffi::c_int;
                        i2 = (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                            * *numK.offset(myrank as isize)
                            * CGlobals::l_cal;
                        'port_c_scope_9607: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_11492: {
                                    *recvCount.offset(j as isize) = (CGlobals::atomnum
                                        + 1 as ::core::ffi::c_int)
                                        * *numK.offset(j as isize)
                                        * CGlobals::l_cal;
                                    *displs.offset(j as isize) = *S_knum.offset(j as isize)
                                        * (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                        * CGlobals::l_cal;
                                }
                                j += 1;
                            }
                        }
                        'port_c_scope_9608: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < 4 as ::core::ffi::c_int {
                                'port_c_scope_11262: {
                                    MPI_Gatherv(
                                        *MulP_BandDivision.offset(j1 as isize)
                                            as *const ::core::ffi::c_void,
                                        i2,
                                        MPI_DOUBLE,
                                        *MulP_Band.offset(j1 as isize) as *mut ::core::ffi::c_void,
                                        recvCount as *const ::core::ffi::c_int,
                                        displs as *const ::core::ffi::c_int,
                                        MPI_DOUBLE,
                                        0 as ::core::ffi::c_int,
                                        MPI_COMM_WORLD,
                                    );
                                    'port_c_scope_11264: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1
                                            <= CGlobals::ClaOrb_MAX
                                                [0 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_11367: {
                                                MPI_Gatherv(
                                                    *(*OrbMulP_BandDivision.offset(j1 as isize))
                                                        .offset(i1 as isize)
                                                        as *const ::core::ffi::c_void,
                                                    i2,
                                                    MPI_DOUBLE,
                                                    *(*OrbMulP_Band.offset(j1 as isize))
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
                                    'port_c_scope_11265: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1
                                            <= CGlobals::ClaOrb_MAX
                                                [1 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_11269: {
                                                MPI_Gatherv(
                                                    *(*Orb2MulP_BandDivision.offset(j1 as isize))
                                                        .offset(i1 as isize)
                                                        as *const ::core::ffi::c_void,
                                                    i2,
                                                    MPI_DOUBLE,
                                                    *(*Orb2MulP_Band.offset(j1 as isize))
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
                            'port_c_scope_10076: {
                                strcpy(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b".AMulPBand\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                fp1 = fopen(
                                    &raw mut fname_MP as *mut ::core::ffi::c_char,
                                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                'port_c_scope_10080: {
                                    l = CGlobals::l_min;
                                    while l <= CGlobals::l_max {
                                        'port_c_scope_10907: {
                                            'port_c_scope_10908: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < size_Tknum {
                                                    'port_c_scope_10912: {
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
                                                            *EIGEN_Band
                                                                .offset((j * n2 + l) as isize),
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"%s\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut Pdata_s
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        'port_c_scope_10915: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k < CGlobals::atomnum {
                                                                'port_c_scope_11010: {
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%20.16f %20.16f \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        *(*MulP_Band.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                    + (l - CGlobals::l_min)) as isize,
                                                                            ),
                                                                        *(*MulP_Band.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                    + (l - CGlobals::l_min)) as isize,
                                                                            ),
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%20.16f %20.16f \0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        *(*MulP_Band.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                    + (l - CGlobals::l_min)) as isize,
                                                                            ),
                                                                        *(*MulP_Band.offset(3 as ::core::ffi::c_int as isize))
                                                                            .offset(
                                                                                (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                    + (l - CGlobals::l_min)) as isize,
                                                                            ),
                                                                    );
                                                                }
                                                                k += 1;
                                                            }
                                                        }
                                                        Count_data += 1;
                                                        line_k = *line_Nk.offset(
                                                            (i - 1 as ::core::ffi::c_int) as isize,
                                                        ) + kgrid_dist(
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                            *(*(*CGlobals::Band_kpath
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(
                                                                3 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*k_xyz.offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(j as isize),
                                                        );
                                                        fprintf(
                                                            fp1,
                                                            b"              %10.6lf\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            line_k,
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
                                'port_c_scope_10082: {
                                    i1 = 0 as ::core::ffi::c_int;
                                    while i1
                                        <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_10499: {
                                            strcpy(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b".AMulPBand_\0" as *const u8
                                                    as *const ::core::ffi::c_char,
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
                                            )
                                                as *mut FILE;
                                            'port_c_scope_10504: {
                                                l = CGlobals::l_min;
                                                while l <= CGlobals::l_max {
                                                    'port_c_scope_10514: {
                                                        'port_c_scope_10515: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < size_Tknum {
                                                                'port_c_scope_10519: {
                                                                    Print_kxyzEig(
                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                        *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(j as isize),
                                                                        *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(j as isize),
                                                                        *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(j as isize),
                                                                        l,
                                                                        *EIGEN_Band.offset((j * n2 + l) as isize),
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                    );
                                                                    'port_c_scope_10522: {
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        while k < CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_10614: {
                                                                                fprintf(
                                                                                    fp1,
                                                                                    b"%20.16f %20.16f \0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    *(*(*OrbMulP_Band.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                    *(*(*OrbMulP_Band.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                );
                                                                                fprintf(
                                                                                    fp1,
                                                                                    b"%20.16f %20.16f \0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    *(*(*OrbMulP_Band.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                    *(*(*OrbMulP_Band.offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                );
                                                                            }
                                                                            k += 1;
                                                                        }
                                                                    }
                                                                    line_k = *line_Nk.offset(
                                                                        (i - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) + kgrid_dist(
                                                                        *(*(*CGlobals::Band_kpath
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                        *(*k_xyz.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(j as isize),
                                                                        *(*(*CGlobals::Band_kpath
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                        *(*k_xyz.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(j as isize),
                                                                        *(*(*CGlobals::Band_kpath
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                        *(*k_xyz.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(j as isize),
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"              %10.6lf\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        line_k,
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
                                'port_c_scope_10083: {
                                    i1 = 1 as ::core::ffi::c_int;
                                    while i1
                                        <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_10087: {
                                            strcpy(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b".AMulPBand_\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            strcat(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                *CGlobals::OrbName.offset(i1 as isize),
                                            );
                                            fp1 = fopen(
                                                &raw mut fname_MP as *mut ::core::ffi::c_char,
                                                b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            'port_c_scope_10092: {
                                                l = CGlobals::l_min;
                                                while l <= CGlobals::l_max {
                                                    'port_c_scope_10102: {
                                                        'port_c_scope_10103: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < size_Tknum {
                                                                'port_c_scope_10107: {
                                                                    Print_kxyzEig(
                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                        *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                                                            .offset(j as isize),
                                                                        *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                                                            .offset(j as isize),
                                                                        *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                                                            .offset(j as isize),
                                                                        l,
                                                                        *EIGEN_Band.offset((j * n2 + l) as isize),
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                    );
                                                                    'port_c_scope_10110: {
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        while k < CGlobals::atomnum
                                                                        {
                                                                            'port_c_scope_10205: {
                                                                                fprintf(
                                                                                    fp1,
                                                                                    b"%20.16f %20.16f \0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    *(*(*Orb2MulP_Band.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                    *(*(*Orb2MulP_Band.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                );
                                                                                fprintf(
                                                                                    fp1,
                                                                                    b"%20.16f %20.16f \0" as *const u8
                                                                                        as *const ::core::ffi::c_char,
                                                                                    *(*(*Orb2MulP_Band.offset(2 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                    *(*(*Orb2MulP_Band.offset(3 as ::core::ffi::c_int as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(
                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal + k * CGlobals::l_cal
                                                                                                + (l - CGlobals::l_min)) as isize,
                                                                                        ),
                                                                                );
                                                                            }
                                                                            k += 1;
                                                                        }
                                                                    }
                                                                    line_k = *line_Nk.offset(
                                                                        (i - 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) + kgrid_dist(
                                                                        *(*(*CGlobals::Band_kpath
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                        *(*k_xyz.offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(j as isize),
                                                                        *(*(*CGlobals::Band_kpath
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                        *(*k_xyz.offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(j as isize),
                                                                        *(*(*CGlobals::Band_kpath
                                                                            .offset(i as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ),
                                                                        *(*k_xyz.offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                        .offset(j as isize),
                                                                    );
                                                                    fprintf(
                                                                        fp1,
                                                                        b"              %10.6lf\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                        line_k,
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
                            }
                        }
                        'port_c_scope_9610: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                free(*k_xyz.offset(j as isize) as *mut ::core::ffi::c_void);
                                j += 1;
                            }
                        }
                        free(k_xyz as *mut ::core::ffi::c_void);
                        free(EIGEN_Band as *mut ::core::ffi::c_void);
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_9881: {
                                'port_c_scope_9882: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_10018: {
                                            free(*MulP_Band.offset(j as isize)
                                                as *mut ::core::ffi::c_void);
                                        }
                                        j += 1;
                                    }
                                }
                                free(MulP_Band as *mut ::core::ffi::c_void);
                                'port_c_scope_9884: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_9958: {
                                            'port_c_scope_9959: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [0 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_9974: {
                                                        free(
                                                            *(*OrbMulP_Band.offset(j as isize))
                                                                .offset(j1 as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                            free(*OrbMulP_Band.offset(j as isize)
                                                as *mut ::core::ffi::c_void);
                                        }
                                        j += 1;
                                    }
                                }
                                free(OrbMulP_Band as *mut ::core::ffi::c_void);
                                'port_c_scope_9886: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_9898: {
                                            'port_c_scope_9899: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [1 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_9914: {
                                                        free(
                                                            *(*Orb2MulP_Band.offset(j as isize))
                                                                .offset(j1 as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                            free(*Orb2MulP_Band.offset(j as isize)
                                                as *mut ::core::ffi::c_void);
                                        }
                                        j += 1;
                                    }
                                }
                                free(Orb2MulP_Band as *mut ::core::ffi::c_void);
                            }
                        }
                        free(numK as *mut ::core::ffi::c_void);
                        'port_c_scope_9615: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_9843: {
                                    free(*MulP_BandDivision.offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(MulP_BandDivision as *mut ::core::ffi::c_void);
                        'port_c_scope_9617: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_9783: {
                                    'port_c_scope_9784: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1
                                            <= CGlobals::ClaOrb_MAX
                                                [0 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_9799: {
                                                free(
                                                    *(*OrbMulP_BandDivision.offset(j as isize))
                                                        .offset(j1 as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j1 += 1;
                                        }
                                    }
                                    free(*OrbMulP_BandDivision.offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(OrbMulP_BandDivision as *mut ::core::ffi::c_void);
                        'port_c_scope_9619: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_9722: {
                                    'port_c_scope_9723: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1
                                            <= CGlobals::ClaOrb_MAX
                                                [1 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_9738: {
                                                free(
                                                    *(*Orb2MulP_BandDivision.offset(j as isize))
                                                        .offset(j1 as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j1 += 1;
                                        }
                                    }
                                    free(*Orb2MulP_BandDivision.offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(Orb2MulP_BandDivision as *mut ::core::ffi::c_void);
                        'port_c_scope_9621: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < 4 as ::core::ffi::c_int {
                                'port_c_scope_9632: {
                                    'port_c_scope_9633: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l < CGlobals::l_cal {
                                            'port_c_scope_9648: {
                                                'port_c_scope_9649: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= CGlobals::atomnum {
                                                        'port_c_scope_9669: {
                                                            free(
                                                                *(*(*CGlobals::Data_MulP
                                                                    .offset(i1 as isize))
                                                                .offset(l as isize))
                                                                .offset(j as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                                free(
                                                    *(*CGlobals::Data_MulP.offset(i1 as isize))
                                                        .offset(l as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            l += 1;
                                        }
                                    }
                                    free(*CGlobals::Data_MulP.offset(i1 as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                i1 += 1;
                            }
                        }
                        free(CGlobals::Data_MulP as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
        }
    }
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_9023: {
            PRINTFF!(
                b"###########################################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            PRINTFF!(
                b"Total MulP data:%4d\n\0" as *const u8 as *const ::core::ffi::c_char,
                Count_data,
            );
            strcpy(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                b".AMulPBand\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_MP as *mut ::core::ffi::c_char,
                b"r+\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
            fprintf(
                fp1,
                b"%6d %4d\n %18.14f %18.14f %18.14f \n %18.14f %18.14f %18.14f \n %18.14f %18.14f %18.14f\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                Count_data,
                CGlobals::atomnum,
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            fclose(fp1);
            'port_c_scope_9032: {
                i1 = 0 as ::core::ffi::c_int;
                while i1 <= CGlobals::ClaOrb_MAX[0 as ::core::ffi::c_int as usize] {
                    'port_c_scope_9253: {
                        strcpy(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b".AMulPBand_\0" as *const u8 as *const ::core::ffi::c_char,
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
                            b"%6d %4d\n %18.14f %18.14f %18.14f \n %18.14f %18.14f %18.14f \n %18.14f %18.14f %18.14f\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            Count_data,
                            CGlobals::atomnum,
                            CGlobals::rtv[1 as ::core::ffi::c_int
                                as usize][1 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[2 as ::core::ffi::c_int
                                as usize][1 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[3 as ::core::ffi::c_int
                                as usize][1 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[1 as ::core::ffi::c_int
                                as usize][2 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[2 as ::core::ffi::c_int
                                as usize][2 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[3 as ::core::ffi::c_int
                                as usize][2 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[1 as ::core::ffi::c_int
                                as usize][3 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[2 as ::core::ffi::c_int
                                as usize][3 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[3 as ::core::ffi::c_int
                                as usize][3 as ::core::ffi::c_int as usize],
                        );
                        fclose(fp1);
                    }
                    i1 += 1;
                }
            }
            'port_c_scope_9033: {
                i1 = 1 as ::core::ffi::c_int;
                while i1 <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                    'port_c_scope_9089: {
                        strcpy(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                        );
                        strcat(
                            &raw mut fname_MP as *mut ::core::ffi::c_char,
                            b".AMulPBand_\0" as *const u8 as *const ::core::ffi::c_char,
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
                            b"%6d %4d\n %18.14f %18.14f %18.14f \n %18.14f %18.14f %18.14f \n %18.14f %18.14f %18.14f\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                            Count_data,
                            CGlobals::atomnum,
                            CGlobals::rtv[1 as ::core::ffi::c_int
                                as usize][1 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[2 as ::core::ffi::c_int
                                as usize][1 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[3 as ::core::ffi::c_int
                                as usize][1 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[1 as ::core::ffi::c_int
                                as usize][2 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[2 as ::core::ffi::c_int
                                as usize][2 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[3 as ::core::ffi::c_int
                                as usize][2 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[1 as ::core::ffi::c_int
                                as usize][3 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[2 as ::core::ffi::c_int
                                as usize][3 as ::core::ffi::c_int as usize],
                            CGlobals::rtv[3 as ::core::ffi::c_int
                                as usize][3 as ::core::ffi::c_int as usize],
                        );
                        fclose(fp1);
                    }
                    i1 += 1;
                }
            }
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
                b"a\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fputs(
                b"pause -1\n\0" as *const u8 as *const ::core::ffi::c_char,
                fp1,
            );
            fclose(fp1);
        }
    }
    free(S_knum as *mut ::core::ffi::c_void);
    free(E_knum as *mut ::core::ffi::c_void);
    free(CGlobals::EIGEN as *mut ::core::ffi::c_void);
    free(line_Nk as *mut ::core::ffi::c_void);
    free(CGlobals::Band_N_perpath as *mut ::core::ffi::c_void);
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_8860: {
            'port_c_scope_8861: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_8936: {
                        'port_c_scope_8937: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_8952: {
                                    free(
                                        *(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Band_kpath.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Band_kpath as *mut ::core::ffi::c_void);
            'port_c_scope_8863: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_8875: {
                        'port_c_scope_8876: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_8892: {
                                    free(
                                        *(*CGlobals::Band_kname.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Band_kname.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Band_kname as *mut ::core::ffi::c_void);
        }
    }
    #[cfg(not(SIGMAEK))]
    {
        free_scfout();
    }
    #[cfg(not(SIGMAEK))]
    {
        if myrank == 0 as ::core::ffi::c_int {
            'port_c_scope_8815: {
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
