// Original source: source/Band_Dispersion.c (not built by the original makefile).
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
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

    fn MPI_Abort(comm: MPI_Comm, errorcode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Bcast(
        buffer: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        root: ::core::ffi::c_int,
        comm: MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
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
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_doublev(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_double,
        defval: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
pub const Shift_K_Point: ::core::ffi::c_double = 0.0f64;

pub unsafe extern "C" fn Band_Dispersion() -> ::core::ffi::c_int {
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
    let mut Orb2MulP_BandDivision: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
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
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut num_procs);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myrank);
    input_open(&raw mut CGlobals::fname as *mut ::core::ffi::c_char);
    r_vec[0 as ::core::ffi::c_int as usize] = -0.2f64;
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
        'port_c_scope_14096: {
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
        'port_c_scope_13667: {
            CGlobals::Band_N_perpath = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_13669: {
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
            'port_c_scope_13671: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_13948: {
                        let fresh0 = &raw mut *CGlobals::Band_kpath.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13950: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_13954: {
                                    let fresh1 = &raw mut *(*CGlobals::Band_kpath
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_13956: {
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
            'port_c_scope_13673: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_13873: {
                        let fresh2 = &raw mut *CGlobals::Band_kname.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_char;
                        'port_c_scope_13875: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_13879: {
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
                'port_c_scope_13676: {
                    'port_c_scope_13702: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Band_Nkpath {
                            'port_c_scope_13740: {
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
                        'port_c_scope_13705: {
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
                'port_c_scope_13677: {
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
    if CGlobals::Band_Nkpath <= 0 {
        crate::port_boundary::Port_unported("Band_Dispersion.c:160-183,620: Band_Nkpath <= 0 leaves Count_data unset and skips .AMulPBand creation");
    }
    if CGlobals::Band_Nkpath >= num_procs {
        crate::port_boundary::Port_unported("Band_Dispersion.c:240-242: path i reaches num_procs and indexes S_knum[i] and numK[i] out of bounds");
    }
    line_Nk = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    *line_Nk.offset(0 as ::core::ffi::c_int as isize) =
        0 as ::core::ffi::c_int as ::core::ffi::c_double;
    'port_c_scope_8757: {
        i = 1 as ::core::ffi::c_int;
        while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_13417: {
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
                        b"line_Nk[%d]:%10.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        *line_Nk.offset(i as isize),
                    );
                }
                if myrank == 0 as ::core::ffi::c_int {
                    PRINTFF!(
                        b"%10.6lf-%10.6lf,%10.6lf-%10.6lf,%10.6lf-%10.6lf\n\0" as *const u8
                            as *const ::core::ffi::c_char,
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
                    );
                }
            }
            i += 1;
        }
    }
    k = 1 as ::core::ffi::c_int;
    'port_c_scope_8759: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_13393: {
                k += *CGlobals::Total_NumOrbs.offset(i as isize);
            }
            i += 1;
        }
    }
    n = k - 1 as ::core::ffi::c_int;
    n2 = 2 as ::core::ffi::c_int * k + 2 as ::core::ffi::c_int;
    if myrank == 0 as ::core::ffi::c_int {
        'port_c_scope_13281: {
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
    'port_c_scope_8766: {
        i = 0 as ::core::ffi::c_int;
        while i < n2 {
            *CGlobals::EIGEN.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_9116: {
            if myrank == 0 as ::core::ffi::c_int {
                'port_c_scope_13020: {
                    PRINTFF!(
                        b"Band.Nkpath: %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::Band_Nkpath,
                    );
                    'port_c_scope_13022: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Band_Nkpath {
                            'port_c_scope_13085: {
                                PRINTFF!(
                                    b"%d (%lf %lf %lf) >>> (%lf %lf %lf) %s %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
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
                                        .offset(2 as ::core::ffi::c_int as isize),
                                );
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
                    fprintf(
                        fp1,
                        b"                                        \0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp1,
                        b"                                        \0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp1,
                        b"                                        \0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fclose(fp1);
                }
            }
            Count_data = 0 as ::core::ffi::c_int;
            'port_c_scope_9119: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::Band_Nkpath {
                    'port_c_scope_9123: {
                        size_Tknum =
                            *CGlobals::Band_N_perpath.offset(i as isize) + 1 as ::core::ffi::c_int;
                        k_xyz = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9126: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                let fresh4 = &raw mut *k_xyz.offset(j as isize);
                                let Port_points = (size_Tknum + 1 as ::core::ffi::c_int) as size_t;
                                *fresh4 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(Port_points),
                                )
                                    as *mut ::core::ffi::c_double;
                                if !(*fresh4).is_null() {
                                    (*fresh4).write_bytes(0, Port_points);
                                }
                                j += 1;
                            }
                        }
                        EIGEN_Band = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    ((size_Tknum + 1 as ::core::ffi::c_int) * n2) as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_9128: {
                            j = 0 as ::core::ffi::c_int;
                            while j < (size_Tknum + 1 as ::core::ffi::c_int) * n2 {
                                *EIGEN_Band.offset(j as isize) = 0.0f64;
                                j += 1;
                            }
                        }
                        T_knum = size_Tknum;
                        'port_c_scope_9130: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_12760: {
                                    if T_knum <= j {
                                        'port_c_scope_12763: {
                                            *S_knum.offset(j as isize) =
                                                -(10 as ::core::ffi::c_int);
                                            *E_knum.offset(j as isize) =
                                                -(100 as ::core::ffi::c_int);
                                        }
                                    } else if T_knum < num_procs {
                                        'port_c_scope_12766: {
                                            *S_knum.offset(j as isize) = j;
                                            *E_knum.offset(j as isize) = j;
                                        }
                                    } else {
                                        'port_c_scope_12767: {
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
                        'port_c_scope_9132: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_12708: {
                                    *numK.offset(j as isize) = *E_knum.offset(j as isize)
                                        - *S_knum.offset(j as isize)
                                        + 1 as ::core::ffi::c_int;
                                    if *numK.offset(j as isize) <= 0 as ::core::ffi::c_int {
                                        'port_c_scope_12712: {
                                            *numK.offset(j as isize) = 0 as ::core::ffi::c_int;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                        'port_c_scope_9133: {
                            j = *S_knum.offset(myrank as isize);
                            while j <= *E_knum.offset(myrank as isize) {
                                'port_c_scope_12411: {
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
                                    'port_c_scope_12422: {
                                        l = 1 as ::core::ffi::c_int;
                                        while l <= 2 as ::core::ffi::c_int * n {
                                            'port_c_scope_12426: {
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
                        'port_c_scope_9134: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_12195: {
                                    if *S_knum.offset(i as isize) >= 0 as ::core::ffi::c_int {
                                        'port_c_scope_12365: {
                                            k = *S_knum.offset(i as isize);
                                            l = *numK.offset(i as isize);
                                        }
                                    } else {
                                        'port_c_scope_12366: {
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
                                        'port_c_scope_12230: {
                                            k = *S_knum.offset(j as isize) * n2;
                                            l = *numK.offset(j as isize) * n2;
                                        }
                                    } else {
                                        'port_c_scope_12231: {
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
                        'port_c_scope_9136: {
                            l = 1 as ::core::ffi::c_int;
                            while l <= 2 as ::core::ffi::c_int * n {
                                'port_c_scope_12090: {
                                    'port_c_scope_12091: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < size_Tknum {
                                            'port_c_scope_12095: {
                                                if (CGlobals::E_Range
                                                    [1 as ::core::ffi::c_int as usize]
                                                    - *EIGEN_Band.offset((j * n2 + l) as isize))
                                                    * (CGlobals::E_Range
                                                        [0 as ::core::ffi::c_int as usize]
                                                        - *EIGEN_Band.offset((j * n2 + l) as isize))
                                                    <= 0 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double
                                                {
                                                    'port_c_scope_12098: {
                                                        if id == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_12101: {
                                                                CGlobals::l_min = l;
                                                                CGlobals::l_max = l;
                                                                id = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else if id == 1 as ::core::ffi::c_int {
                                                            'port_c_scope_12104: {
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
                            MPI_Abort(MPI_COMM_WORLD, 1 as ::core::ffi::c_int);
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
                            'port_c_scope_11613: {
                                strcpy(
                                    &raw mut fname_BandAll as *mut ::core::ffi::c_char,
                                    &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
                                );
                                strcat(
                                    &raw mut fname_BandAll as *mut ::core::ffi::c_char,
                                    b".BAND\0" as *const u8 as *const ::core::ffi::c_char,
                                );
                                fp1 = fopen(
                                    &raw mut fname_BandAll as *mut ::core::ffi::c_char,
                                    b"a\0" as *const u8 as *const ::core::ffi::c_char,
                                ) as *mut FILE;
                                'port_c_scope_11617: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_11866: {
                                            'port_c_scope_11867: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < size_Tknum {
                                                    'port_c_scope_11879: {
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
                                                            b"%10.6lf %10.6lf\n\0" as *const u8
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
                                'port_c_scope_11619: {
                                    l = CGlobals::l_min;
                                    while l <= CGlobals::l_max {
                                        'port_c_scope_11623: {
                                            strcpy(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                &raw mut CGlobals::fname_out
                                                    as *mut ::core::ffi::c_char,
                                            );
                                            name_Nband(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                b"_\0" as *const u8 as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                i,
                                            );
                                            name_Nband(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                b".Band\0" as *const u8
                                                    as *const ::core::ffi::c_char
                                                    as *mut ::core::ffi::c_char,
                                                l,
                                            );
                                            PRINTFF!(
                                                b"rep \"%s\" \n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                            );
                                            fp1 = fopen(
                                                &raw mut fname_Band as *mut ::core::ffi::c_char,
                                                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                            )
                                                as *mut FILE;
                                            'port_c_scope_11629: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < size_Tknum {
                                                    'port_c_scope_11639: {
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
                                                            'port_c_scope_11643: {
                                                                fprintf(
                                                                    fp1,
                                                                    b"%10.6lf %10.6lf\n\0" as *const u8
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
                            }
                        }
                        CGlobals::Data_MulP = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9143: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < 4 as ::core::ffi::c_int {
                                'port_c_scope_11470: {
                                    let fresh5 = &raw mut *CGlobals::Data_MulP.offset(i1 as isize);
                                    *fresh5 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(CGlobals::l_cal as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_11472: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l < CGlobals::l_cal {
                                            'port_c_scope_11476: {
                                                let fresh6 = &raw mut *(*CGlobals::Data_MulP
                                                    .offset(i1 as isize))
                                                .offset(l as isize);
                                                *fresh6 = malloc(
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
                                                'port_c_scope_11478: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= CGlobals::atomnum {
                                                        'port_c_scope_11482: {
                                                            let fresh7 =
                                                                &raw mut *(*(*CGlobals::Data_MulP
                                                                    .offset(i1 as isize))
                                                                .offset(l as isize))
                                                                .offset(j as isize);
                                                            *fresh7 = malloc(
                                                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                    .wrapping_mul((CGlobals::TNO_MAX + 1 as ::core::ffi::c_int) as size_t),
                                                            ) as *mut ::core::ffi::c_double;
                                                            'port_c_scope_11484: {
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
                            'port_c_scope_11375: {
                                'port_c_scope_11376: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_11380: {
                                            let fresh8 = &raw mut *MulP_Band.offset(j as isize);
                                            *fresh8 = malloc(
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
                                            'port_c_scope_11382: {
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
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_11235: {
                                OrbMulP_Band = malloc(
                                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(4 as size_t),
                                )
                                    as *mut *mut *mut ::core::ffi::c_double;
                                'port_c_scope_11237: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_11241: {
                                            let fresh9 = &raw mut *OrbMulP_Band.offset(j as isize);
                                            *fresh9 =
                                                malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (CGlobals::ClaOrb_MAX
                                                                [0 as ::core::ffi::c_int as usize]
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_11243: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [0 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_11247: {
                                                        let fresh10 = &raw mut *(*OrbMulP_Band
                                                            .offset(j as isize))
                                                        .offset(j1 as isize);
                                                        *fresh10 = malloc(
                                                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                .wrapping_mul(
                                                                    ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                        * (size_Tknum + 1 as ::core::ffi::c_int) * CGlobals::l_cal) as size_t,
                                                                ),
                                                        ) as *mut ::core::ffi::c_double;
                                                        'port_c_scope_11249: {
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
                                        j += 1;
                                    }
                                }
                            }
                        }
                        Orb2MulP_Band = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9148: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_11098: {
                                    let fresh11 = &raw mut *Orb2MulP_Band.offset(j as isize);
                                    *fresh11 = malloc(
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
                                        'port_c_scope_11102: {
                                            'port_c_scope_11103: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [1 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_11107: {
                                                        let fresh12 = &raw mut *(*Orb2MulP_Band
                                                            .offset(j as isize))
                                                        .offset(j1 as isize);
                                                        *fresh12 = malloc(
                                                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                .wrapping_mul(
                                                                    ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                        * (size_Tknum + 1 as ::core::ffi::c_int) * CGlobals::l_cal) as size_t,
                                                                ),
                                                        ) as *mut ::core::ffi::c_double;
                                                        'port_c_scope_11109: {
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
                        'port_c_scope_9150: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_11009: {
                                    let fresh13 = &raw mut *MulP_BandDivision.offset(j as isize);
                                    *fresh13 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    * *numK.offset(myrank as isize)
                                                    * CGlobals::l_cal)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_11011: {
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
                        Orb2MulP_BandDivision = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9152: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_10874: {
                                    let fresh14 =
                                        &raw mut *Orb2MulP_BandDivision.offset(j as isize);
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
                                    'port_c_scope_10876: {
                                        j1 = 0 as ::core::ffi::c_int;
                                        while j1
                                            <= CGlobals::ClaOrb_MAX
                                                [1 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_10880: {
                                                let fresh15 = &raw mut *(*Orb2MulP_BandDivision
                                                    .offset(j as isize))
                                                .offset(j1 as isize);
                                                *fresh15 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            ((CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                                * *numK.offset(myrank as isize) * CGlobals::l_cal) as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_10882: {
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
                        'port_c_scope_9153: {
                            j = *S_knum.offset(myrank as isize);
                            while j <= *E_knum.offset(myrank as isize) {
                                'port_c_scope_10620: {
                                    EigenValue_Problem(
                                        *(*k_xyz.offset(0 as ::core::ffi::c_int as isize))
                                            .offset(j as isize),
                                        *(*k_xyz.offset(1 as ::core::ffi::c_int as isize))
                                            .offset(j as isize),
                                        *(*k_xyz.offset(2 as ::core::ffi::c_int as isize))
                                            .offset(j as isize),
                                        1 as ::core::ffi::c_int,
                                    );
                                    'port_c_scope_10622: {
                                        l = CGlobals::l_min;
                                        while l <= CGlobals::l_max {
                                            'port_c_scope_10626: {
                                                'port_c_scope_10627: {
                                                    i2 = 0 as ::core::ffi::c_int;
                                                    while i2 < CGlobals::atomnum {
                                                        'port_c_scope_10631: {
                                                            'port_c_scope_10632: {
                                                                j1 = 0 as ::core::ffi::c_int;
                                                                while j1 < 4 as ::core::ffi::c_int {
                                                                    'port_c_scope_10636: {
                                                                        'port_c_scope_10637: {
                                                                            i1 = 0 as ::core::ffi::c_int;
                                                                            while i1
                                                                                < *CGlobals::Total_NumOrbs
                                                                                    .offset((i2 + 1 as ::core::ffi::c_int) as isize)
                                                                            {
                                                                                'port_c_scope_10641: {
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
                        'port_c_scope_9154: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_10391: {
                                    l = *E_knum.offset(j as isize) - *S_knum.offset(j as isize)
                                        + 1 as ::core::ffi::c_int;
                                    if l < 0 as ::core::ffi::c_int {
                                        'port_c_scope_10570: {
                                            l = 0 as ::core::ffi::c_int;
                                            k = 0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_10571: {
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
                                        'port_c_scope_10430: {
                                            l = 0 as ::core::ffi::c_int;
                                            k = 0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_10431: {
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
                        let mut Port_dummy = 0.0f64;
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
                        'port_c_scope_9158: {
                            j = 0 as ::core::ffi::c_int;
                            while j < num_procs {
                                'port_c_scope_10318: {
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
                        'port_c_scope_9159: {
                            j1 = 0 as ::core::ffi::c_int;
                            while j1 < 4 as ::core::ffi::c_int {
                                'port_c_scope_10161: {
                                    MPI_Gatherv(
                                        *MulP_BandDivision.offset(j1 as isize)
                                            as *const ::core::ffi::c_void,
                                        i2,
                                        MPI_DOUBLE,
                                        Port_recvbuf(myrank, &mut Port_dummy, || {
                                            *MulP_Band.offset(j1 as isize)
                                                as *mut ::core::ffi::c_void
                                        }),
                                        recvCount as *const ::core::ffi::c_int,
                                        displs as *const ::core::ffi::c_int,
                                        MPI_DOUBLE,
                                        0 as ::core::ffi::c_int,
                                        MPI_COMM_WORLD,
                                    );
                                    'port_c_scope_10163: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1
                                            <= CGlobals::ClaOrb_MAX
                                                [1 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_10167: {
                                                MPI_Gatherv(
                                                    *(*Orb2MulP_BandDivision.offset(j1 as isize))
                                                        .offset(i1 as isize)
                                                        as *const ::core::ffi::c_void,
                                                    i2,
                                                    MPI_DOUBLE,
                                                    Port_recvbuf(myrank, &mut Port_dummy, || {
                                                        *(*Orb2MulP_Band.offset(j1 as isize))
                                                            .offset(i1 as isize)
                                                            as *mut ::core::ffi::c_void
                                                    }),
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
                            'port_c_scope_9971: {
                                'port_c_scope_9972: {
                                    l = CGlobals::l_min;
                                    while l <= CGlobals::l_max {
                                        'port_c_scope_9976: {
                                            'port_c_scope_9977: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < size_Tknum {
                                                    'port_c_scope_9981: {
                                                        'port_c_scope_9982: {
                                                            id = 0 as ::core::ffi::c_int;
                                                            while id < CGlobals::atomnum {
                                                                'port_c_scope_9986: {
                                                                    'port_c_scope_9987: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 <= CGlobals::ClaOrb_MAX[0
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        {
                                                                            'port_c_scope_9991: {
                                                                                'port_c_scope_9992: {
                                                                                    i2 = 0 as ::core::ffi::c_int;
                                                                                    while i2 <= CGlobals::ClaOrb_MAX[1 as ::core::ffi::c_int as usize] {
                                                                                        'port_c_scope_9996: {
                                                                                            if CGlobals::OrbSym[i1 as usize][0 as ::core::ffi::c_int as usize]
                                                                                                as ::core::ffi::c_int
                                                                                                == *(*CGlobals::OrbName.offset(i2 as isize))
                                                                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                                                                    as ::core::ffi::c_int
                                                                                            {
                                                                                                'port_c_scope_9999: {
                                                                                                    'port_c_scope_10000: {
                                                                                                        j1 = 0 as ::core::ffi::c_int;
                                                                                                        while j1 < 4 as ::core::ffi::c_int {
                                                                                                            'port_c_scope_10004: {
                                                                                                                *(*(*OrbMulP_Band.offset(j1 as isize)).offset(i1 as isize))
                                                                                                                    .offset(
                                                                                                                        (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal
                                                                                                                            + id * CGlobals::l_cal + (l - CGlobals::l_min)) as isize,
                                                                                                                    )
                                                                                                                    += *(*(*Orb2MulP_Band.offset(j1 as isize))
                                                                                                                        .offset(i2 as isize))
                                                                                                                        .offset(
                                                                                                                            (j * (CGlobals::atomnum + 1 as ::core::ffi::c_int) * CGlobals::l_cal
                                                                                                                                + id * CGlobals::l_cal + (l - CGlobals::l_min)) as isize,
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
                                                                id += 1;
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
                        }
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_9548: {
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
                                'port_c_scope_9552: {
                                    l = 1 as ::core::ffi::c_int;
                                    while l <= 2 as ::core::ffi::c_int * n {
                                        'port_c_scope_9562: {
                                            'port_c_scope_9563: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < size_Tknum {
                                                    'port_c_scope_9567: {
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
                                                            'port_c_scope_9570: {
                                                                Print_kxyzEig(
                                                                    &raw mut Pdata_s
                                                                        as *mut ::core::ffi::c_char,
                                                                    *(*k_xyz.offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize),
                                                                    *(*k_xyz.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize),
                                                                    *(*k_xyz.offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize),
                                                                    l,
                                                                    *EIGEN_Band.offset(
                                                                        (j * n2 + l) as isize,
                                                                    ),
                                                                );
                                                                fprintf(
                                                                    fp1,
                                                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    &raw mut Pdata_s as *mut ::core::ffi::c_char,
                                                                );
                                                                'port_c_scope_9573: {
                                                                    k = 0 as ::core::ffi::c_int;
                                                                    while k < CGlobals::atomnum {
                                                                        'port_c_scope_9671: {
                                                                            fprintf(
                                                                                fp1,
                                                                                b"%10.6lf %10.6lf \0" as *const u8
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
                                                                                b"%10.6lf %10.6lf \0" as *const u8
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
                                                                    (i - 1 as ::core::ffi::c_int)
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
                                                        }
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
                        }
                        'port_c_scope_9162: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                free(*k_xyz.offset(j as isize) as *mut ::core::ffi::c_void);
                                j += 1;
                            }
                        }
                        free(k_xyz as *mut ::core::ffi::c_void);
                        free(EIGEN_Band as *mut ::core::ffi::c_void);
                        if myrank == 0 as ::core::ffi::c_int {
                            'port_c_scope_9379: {
                                'port_c_scope_9380: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_9490: {
                                            free(*MulP_Band.offset(j as isize)
                                                as *mut ::core::ffi::c_void);
                                        }
                                        j += 1;
                                    }
                                }
                                'port_c_scope_9381: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_9437: {
                                            'port_c_scope_9438: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [0 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_9453: {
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
                                'port_c_scope_9383: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 4 as ::core::ffi::c_int {
                                        'port_c_scope_9387: {
                                            'port_c_scope_9388: {
                                                j1 = 0 as ::core::ffi::c_int;
                                                while j1
                                                    <= CGlobals::ClaOrb_MAX
                                                        [1 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_9392: {
                                                        free(
                                                            *(*Orb2MulP_Band.offset(j as isize))
                                                                .offset(j1 as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    j1 += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                        }
                        free(MulP_Band as *mut ::core::ffi::c_void);
                        'port_c_scope_9167: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_9352: {
                                    free(*Orb2MulP_Band.offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(Orb2MulP_Band as *mut ::core::ffi::c_void);
                        free(numK as *mut ::core::ffi::c_void);
                        'port_c_scope_9170: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_9305: {
                                    free(*MulP_BandDivision.offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(MulP_BandDivision as *mut ::core::ffi::c_void);
                        'port_c_scope_9172: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_9276: {
                                    free(*Orb2MulP_BandDivision.offset(j as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                j += 1;
                            }
                        }
                        free(Orb2MulP_BandDivision as *mut ::core::ffi::c_void);
                        'port_c_scope_9174: {
                            i1 = 0 as ::core::ffi::c_int;
                            while i1 < 4 as ::core::ffi::c_int {
                                'port_c_scope_9185: {
                                    'port_c_scope_9186: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l < CGlobals::l_cal {
                                            'port_c_scope_9202: {
                                                'port_c_scope_9203: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j <= CGlobals::atomnum {
                                                        'port_c_scope_9223: {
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
        'port_c_scope_8941: {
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
            if fp1.is_null() {
                crate::port_boundary::Port_unported(
                    "Band_Dispersion.c:623-624: cannot reopen .AMulPBand for fseek",
                );
            }
            fseek(fp1, 0 as ::core::ffi::c_long, SEEK_SET);
            fprintf(
                fp1,
                b"%6d %4d   \n %10.6lf %10.6lf %10.6lf \n %10.6lf %10.6lf %10.6lf \n %10.6lf %10.6lf %10.6lf \n\0"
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
        }
    }
    free(S_knum as *mut ::core::ffi::c_void);
    free(E_knum as *mut ::core::ffi::c_void);
    free(CGlobals::EIGEN as *mut ::core::ffi::c_void);
    free(line_Nk as *mut ::core::ffi::c_void);
    free(CGlobals::Band_N_perpath as *mut ::core::ffi::c_void);
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_8778: {
            'port_c_scope_8779: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_8854: {
                        'port_c_scope_8855: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_8870: {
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
            'port_c_scope_8781: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_8793: {
                        'port_c_scope_8794: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_8810: {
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
    return 0 as ::core::ffi::c_int;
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
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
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
        pub(super) static mut l_min: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_cal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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

// MPI_Gatherv ignores recvbuf off root. Only root has initialized the pointer slots.
fn Port_recvbuf(
    Port_rank: ::core::ffi::c_int,
    Port_dummy: &mut f64,
    Port_root: impl FnOnce() -> *mut ::core::ffi::c_void,
) -> *mut ::core::ffi::c_void {
    if Port_rank == 0 {
        Port_root()
    } else {
        ::core::ptr::from_mut(Port_dummy).cast()
    }
}

// Rust-only optional test access (feature port-test-probes): a C symbol
// Port_<module>_<function> for each original external function, which keeps
// Rust module linkage above.
#[cfg(feature = "port-test-probes")]
pub mod Port_test_probe {
    use super::*;
    #[no_mangle]
    pub unsafe extern "C" fn Port_Band_Dispersion_Band_Dispersion() -> ::core::ffi::c_int {
        super::Band_Dispersion()
    }
}
