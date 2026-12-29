// Original source: source/read_scfout.c.
// /**********************************************************************
//   read_scfout.c:
//
//   read_scfout.c is a subroutine to read a binary file,
//   filename.scfout.
//
//   Log of read_scfout.c:
//
//   02/Jul./2003  Released by T. Ozaki
//   22/Aug./2011  Released by H. Kotaka
//   17/Sep./2019  Modified by N. Yamaguchi
//
//  ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn puts(__s: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;

    fn MPI_Abort(comm: MPI_Comm, errorcode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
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
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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

pub const MAX_LINE_SIZE: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 1048576 as ::core::ffi::c_int;
pub const SCFOUT_VERSION: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub const LATEST_VERSION: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn read_scfout(mut argv: *mut *mut ::core::ffi::c_char) {
    static mut fp: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
    let mut myid: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myid);
    fp = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast() {
        'port_c_scope_3349: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            if myid == 0 as ::core::ffi::c_int {
                'port_c_scope_9574: {
                    printf(
                        b"\nRead the scfout file (%s)\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *argv.offset(1 as ::core::ffi::c_int as isize),
                    );
                    fflush(CGlobals::stdout);
                }
            }
            Input(fp);
            fclose(fp);
        }
    } else {
        'port_c_scope_3350: {
            printf(
                b"Failure of reading the scfout file (%s).\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
            fflush(CGlobals::stdout);
            MPI_Abort(MPI_COMM_WORLD, 1 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn Input(mut fp: *mut FILE) {
    static mut Gc_AN: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut h_AN: ::core::ffi::c_int = 0;
    mod Port_Input_statics {
        pub(super) static mut i: ::core::ffi::c_int = 0;
        pub(super) static mut j: ::core::ffi::c_int = 0;
    }

    static mut can: ::core::ffi::c_int = 0;
    static mut Gh_AN: ::core::ffi::c_int = 0;
    static mut wan1: ::core::ffi::c_int = 0;
    static mut wan2: ::core::ffi::c_int = 0;
    static mut TNO1: ::core::ffi::c_int = 0;
    static mut TNO2: ::core::ffi::c_int = 0;
    static mut spin: ::core::ffi::c_int = 0;
    static mut Rn: ::core::ffi::c_int = 0;
    static mut num_lines: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut q_AN: ::core::ffi::c_int = 0;
    static mut Gq_AN: ::core::ffi::c_int = 0;
    static mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    static mut p_vec: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    static mut d_vec: [::core::ffi::c_double; 20] = [0.; 20];
    static mut makeinp: [::core::ffi::c_char; 100] = [0; 100];
    static mut strg: [::core::ffi::c_char; MAX_LINE_SIZE as usize] = [0; MAX_LINE_SIZE as usize];
    let mut direction: ::core::ffi::c_int = 0;
    let mut order: ::core::ffi::c_int = 0;
    let mut fp_makeinp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    fread(
        &raw mut i_vec as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        6 as size_t,
        fp,
    );
    let mut conversionSwitch: ::core::ffi::c_int = 0;
    if i_vec[1 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        && i_vec[1 as ::core::ffi::c_int as usize] < 0 as ::core::ffi::c_int
        || i_vec[1 as ::core::ffi::c_int as usize]
            > LATEST_VERSION as ::core::ffi::c_int * 4 as ::core::ffi::c_int
                + 3 as ::core::ffi::c_int
    {
        'port_c_scope_9391: {
            conversionSwitch = 1 as ::core::ffi::c_int;
            let mut i: ::core::ffi::c_int = 0;
            'port_c_scope_9399: {
                i = 0 as ::core::ffi::c_int;
                while i < 6 as ::core::ffi::c_int {
                    'port_c_scope_9458: {
                        let mut value: ::core::ffi::c_int =
                            *(&raw mut i_vec as *mut ::core::ffi::c_int).offset(i as isize);
                        let mut r#in: *mut ::core::ffi::c_char =
                            &raw mut value as *mut ::core::ffi::c_char;
                        let mut out: *mut ::core::ffi::c_char =
                            (&raw mut i_vec as *mut ::core::ffi::c_int).offset(i as isize)
                                as *mut ::core::ffi::c_char;
                        let mut j: ::core::ffi::c_int = 0;
                        'port_c_scope_9463: {
                            j = 0 as ::core::ffi::c_int;
                            while (j as usize)
                                < ::core::mem::size_of::<::core::ffi::c_int>() as usize
                            {
                                'port_c_scope_9467: {
                                    *out.offset(j as isize) = *r#in.offset(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as usize)
                                            .wrapping_sub(j as usize)
                                            .wrapping_sub(1 as usize)
                                            as isize,
                                    );
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if i_vec[1 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
                && i_vec[1 as ::core::ffi::c_int as usize] < 0 as ::core::ffi::c_int
                || i_vec[1 as ::core::ffi::c_int as usize]
                    > LATEST_VERSION as ::core::ffi::c_int * 4 as ::core::ffi::c_int
                        + 3 as ::core::ffi::c_int
            {
                'port_c_scope_9402: {
                    puts(
                        b"Error: Mismatch of the endianness\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                    MPI_Abort(MPI_COMM_WORLD, 1 as ::core::ffi::c_int);
                }
            }
        }
    } else {
        'port_c_scope_9392: {
            conversionSwitch = 0 as ::core::ffi::c_int;
        }
    }
    CGlobals::atomnum = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::SpinP_switch = i_vec[1 as ::core::ffi::c_int as usize] % 4 as ::core::ffi::c_int;
    CGlobals::version = i_vec[1 as ::core::ffi::c_int as usize] / 4 as ::core::ffi::c_int;
    let mut myid: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myid);
    let mut openmxVersion: *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<::core::ffi::c_char>();
    if CGlobals::version == 0 as ::core::ffi::c_int {
        'port_c_scope_9297: {
            openmxVersion = b"3.7, 3.8 or an older distribution\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    } else if CGlobals::version == 1 as ::core::ffi::c_int {
        'port_c_scope_9300: {
            openmxVersion = b"3.7.x (for development of HWC)\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    } else if CGlobals::version == 2 as ::core::ffi::c_int {
        'port_c_scope_9303: {
            openmxVersion = b"3.7.x (for development of HWF)\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    } else if CGlobals::version == 3 as ::core::ffi::c_int {
        'port_c_scope_9306: {
            openmxVersion = b"3.9 or 4.0\0" as *const u8 as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
        }
    }
    if CGlobals::version != SCFOUT_VERSION {
        'port_c_scope_9258: {
            if myid == 0 as ::core::ffi::c_int {
                'port_c_scope_9273: {
                    printf(
                        b"The file format of the SCFOUT file:  %d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::version,
                    );
                    printf(
                        b"The vesion is not supported by the current read_scfout\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_9188: {
            puts(b"***\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"The file format of the SCFOUT file:  %d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::version,
            );
            puts(
                b"And it supports the following functions:\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            puts(b"- jx\0" as *const u8 as *const ::core::ffi::c_char);
            puts(b"- polB\0" as *const u8 as *const ::core::ffi::c_char);
            puts(b"- kSpin\0" as *const u8 as *const ::core::ffi::c_char);
            puts(b"- Z2FH\0" as *const u8 as *const ::core::ffi::c_char);
            puts(b"- calB\0" as *const u8 as *const ::core::ffi::c_char);
            puts(b"***\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    CGlobals::Catomnum = i_vec[2 as ::core::ffi::c_int as usize];
    CGlobals::Latomnum = i_vec[3 as ::core::ffi::c_int as usize];
    CGlobals::Ratomnum = i_vec[4 as ::core::ffi::c_int as usize];
    CGlobals::TCpyCell = i_vec[5 as ::core::ffi::c_int as usize];
    macro_rules! FREAD {
        ($POINTER:expr, $SIZE:expr, $NUMBER:expr, $FILE_POINTER:expr $(,)?) => {{
            fread(
                $POINTER as *mut ::core::ffi::c_void,
                $SIZE,
                $NUMBER as size_t,
                $FILE_POINTER,
            );
            if conversionSwitch != 0 {
                let mut dATA: ::core::ffi::c_int = 0;
                while dATA < $NUMBER {
                    let out = ($POINTER).offset(dATA as isize) as *mut ::core::ffi::c_char;
                    let mut bYTE: ::core::ffi::c_int = 0;
                    while (bYTE as usize) < $SIZE / 2 {
                        let tmp = *out.offset(bYTE as isize);
                        *out.offset(bYTE as isize) =
                            *out.offset(($SIZE - bYTE as usize - 1) as isize);
                        *out.offset(($SIZE - bYTE as usize - 1) as isize) = tmp;
                        bYTE += 1;
                    }
                    dATA += 1;
                }
            }
        }};
    }
    FREAD!(
        &raw mut i_vec as *mut ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>(),
        1,
        fp,
    );
    CGlobals::order_max = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::atv = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3452: {
        Rn = 0 as ::core::ffi::c_int;
        while Rn <= CGlobals::TCpyCell {
            'port_c_scope_9010: {
                let fresh0 = &raw mut *CGlobals::atv.offset(Rn as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            Rn += 1;
        }
    }
    'port_c_scope_3453: {
        Rn = 0 as ::core::ffi::c_int;
        while Rn <= CGlobals::TCpyCell {
            'port_c_scope_8887: {
                FREAD!(
                    *CGlobals::atv.offset(Rn as isize),
                    ::core::mem::size_of::<::core::ffi::c_double>(),
                    4,
                    fp,
                );
            }
            Rn += 1;
        }
    }
    CGlobals::atv_ijk = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::TCpyCell + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_3455: {
        Rn = 0 as ::core::ffi::c_int;
        while Rn <= CGlobals::TCpyCell {
            'port_c_scope_8846: {
                let fresh1 = &raw mut *CGlobals::atv_ijk.offset(Rn as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            Rn += 1;
        }
    }
    'port_c_scope_3456: {
        Rn = 0 as ::core::ffi::c_int;
        while Rn <= CGlobals::TCpyCell {
            'port_c_scope_8721: {
                FREAD!(
                    *CGlobals::atv_ijk.offset(Rn as isize),
                    ::core::mem::size_of::<::core::ffi::c_int>(),
                    4,
                    fp,
                );
            }
            Rn += 1;
        }
    }
    CGlobals::Total_NumOrbs = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::FNAN = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    p_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut ::core::ffi::c_int;
    FREAD!(
        p_vec,
        ::core::mem::size_of::<::core::ffi::c_int>(),
        CGlobals::atomnum,
        fp,
    );
    *CGlobals::Total_NumOrbs.offset(0 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    'port_c_scope_3462: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_8546: {
                *CGlobals::Total_NumOrbs.offset(ct_AN as isize) =
                    *p_vec.offset((ct_AN - 1 as ::core::ffi::c_int) as isize);
            }
            ct_AN += 1;
        }
    }
    free(p_vec as *mut ::core::ffi::c_void);
    p_vec = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::atomnum as size_t),
    ) as *mut ::core::ffi::c_int;
    FREAD!(
        p_vec,
        ::core::mem::size_of::<::core::ffi::c_int>(),
        CGlobals::atomnum,
        fp,
    );
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_3467: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_8393: {
                *CGlobals::FNAN.offset(ct_AN as isize) =
                    *p_vec.offset((ct_AN - 1 as ::core::ffi::c_int) as isize);
            }
            ct_AN += 1;
        }
    }
    free(p_vec as *mut ::core::ffi::c_void);
    CGlobals::natn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_3470: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_8336: {
                let fresh2 = &raw mut *CGlobals::natn.offset(ct_AN as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        (*CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int)
                            as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
            }
            ct_AN += 1;
        }
    }
    CGlobals::ncn = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_3472: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_8287: {
                let fresh3 = &raw mut *CGlobals::ncn.offset(ct_AN as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        (*CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int)
                            as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
            }
            ct_AN += 1;
        }
    }
    'port_c_scope_3473: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_8151: {
                FREAD!(
                    *CGlobals::natn.offset(ct_AN as isize),
                    ::core::mem::size_of::<::core::ffi::c_int>(),
                    *CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int,
                    fp,
                );
            }
            ct_AN += 1;
        }
    }
    'port_c_scope_3474: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_8014: {
                FREAD!(
                    *CGlobals::ncn.offset(ct_AN as isize),
                    ::core::mem::size_of::<::core::ffi::c_int>(),
                    *CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int,
                    fp,
                );
            }
            ct_AN += 1;
        }
    }
    FREAD!(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ::core::mem::size_of::<::core::ffi::c_double>(),
        4,
        fp,
    );
    FREAD!(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ::core::mem::size_of::<::core::ffi::c_double>(),
        4,
        fp,
    );
    FREAD!(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ::core::mem::size_of::<::core::ffi::c_double>(),
        4,
        fp,
    );
    FREAD!(
        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ::core::mem::size_of::<::core::ffi::c_double>(),
        4,
        fp,
    );
    FREAD!(
        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ::core::mem::size_of::<::core::ffi::c_double>(),
        4,
        fp,
    );
    FREAD!(
        &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        ::core::mem::size_of::<::core::ffi::c_double>(),
        4,
        fp,
    );
    CGlobals::Gxyz = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3482: {
        Port_Input_statics::i = 0 as ::core::ffi::c_int;
        while Port_Input_statics::i < CGlobals::atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_7324: {
                let fresh4 = &raw mut *CGlobals::Gxyz.offset(Port_Input_statics::i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(60 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            Port_Input_statics::i += 1;
        }
    }
    'port_c_scope_3483: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_7201: {
                FREAD!(
                    *CGlobals::Gxyz.offset(ct_AN as isize),
                    ::core::mem::size_of::<::core::ffi::c_double>(),
                    4,
                    fp,
                );
            }
            ct_AN += 1;
        }
    }
    CGlobals::Hks = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3485: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_6992: {
                let fresh5 = &raw mut *CGlobals::Hks.offset(spin as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_6994: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_6998: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            let fresh6 = &raw mut *(*CGlobals::Hks.offset(spin as isize))
                                .offset(ct_AN as isize);
                            *fresh6 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(ct_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_7001: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_7005: {
                                        let fresh7 = &raw mut *(*(*CGlobals::Hks
                                            .offset(spin as isize))
                                        .offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh7 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(TNO1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        if ct_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_7050: {
                                                TNO2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_7051: {
                                                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                                    .offset(h_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                            }
                                        }
                                        'port_c_scope_7008: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_7012: {
                                                    let fresh8 = &raw mut *(*(*(*CGlobals::Hks
                                                        .offset(spin as isize))
                                                    .offset(ct_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(Port_Input_statics::i as isize);
                                                    *fresh8 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(TNO2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_6742: {
            CGlobals::iHks = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_6744: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 3 as ::core::ffi::c_int {
                    'port_c_scope_6748: {
                        let fresh9 = &raw mut *CGlobals::iHks.offset(spin as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_6750: {
                            ct_AN = 0 as ::core::ffi::c_int;
                            while ct_AN <= CGlobals::atomnum {
                                'port_c_scope_6754: {
                                    TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                    let fresh10 = &raw mut *(*CGlobals::iHks.offset(spin as isize))
                                        .offset(ct_AN as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (*CGlobals::FNAN.offset(ct_AN as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_6757: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                            'port_c_scope_6761: {
                                                let fresh11 = &raw mut *(*(*CGlobals::iHks
                                                    .offset(spin as isize))
                                                .offset(ct_AN as isize))
                                                .offset(h_AN as isize);
                                                *fresh11 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(TNO1 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                if ct_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_6843: {
                                                        TNO2 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_6844: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(ct_AN as isize))
                                                        .offset(h_AN as isize);
                                                        TNO2 = *CGlobals::Total_NumOrbs
                                                            .offset(Gh_AN as isize);
                                                    }
                                                }
                                                'port_c_scope_6764: {
                                                    Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                                    while Port_Input_statics::i < TNO1 {
                                                        'port_c_scope_6768: {
                                                            let fresh12 =
                                                                &raw mut *(*(*(*CGlobals::iHks
                                                                    .offset(spin as isize))
                                                                .offset(ct_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(
                                                                    Port_Input_statics::i as isize,
                                                                );
                                                            *fresh12 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(TNO2 as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                            'port_c_scope_6770: {
                                                                Port_Input_statics::j =
                                                                    0 as ::core::ffi::c_int;
                                                                while Port_Input_statics::j < TNO2 {
                                                                    *(*(*(*(*CGlobals::iHks
                                                                        .offset(
                                                                            spin as isize,
                                                                        ))
                                                                    .offset(ct_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(
                                                                        Port_Input_statics::i
                                                                            as isize,
                                                                    ))
                                                                    .offset(
                                                                        Port_Input_statics::j
                                                                            as isize,
                                                                    ) = 0.0f64;
                                                                    Port_Input_statics::j += 1;
                                                                }
                                                            }
                                                        }
                                                        Port_Input_statics::i += 1;
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                                ct_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    CGlobals::OLP = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3488: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_6579: {
                TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                let fresh13 = &raw mut *CGlobals::OLP.offset(ct_AN as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(ct_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_6582: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        'port_c_scope_6586: {
                            let fresh14 = &raw mut *(*CGlobals::OLP.offset(ct_AN as isize))
                                .offset(h_AN as isize);
                            *fresh14 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(TNO1 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            if ct_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_6627: {
                                    TNO2 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_6628: {
                                    Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                    TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                }
                            }
                            'port_c_scope_6589: {
                                Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                while Port_Input_statics::i < TNO1 {
                                    'port_c_scope_6593: {
                                        let fresh15 = &raw mut *(*(*CGlobals::OLP
                                            .offset(ct_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(Port_Input_statics::i as isize);
                                        *fresh15 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(TNO2 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    Port_Input_statics::i += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            ct_AN += 1;
        }
    }
    CGlobals::OLPpo = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3490: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_6330: {
                let fresh16 = &raw mut *CGlobals::OLPpo.offset(direction as isize);
                *fresh16 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(CGlobals::order_max as size_t),
                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_6332: {
                    order = 0 as ::core::ffi::c_int;
                    while order < CGlobals::order_max {
                        'port_c_scope_6336: {
                            let fresh17 = &raw mut *(*CGlobals::OLPpo.offset(direction as isize))
                                .offset(order as isize);
                            *fresh17 = malloc(
                                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t,
                                    ),
                            )
                                as *mut *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_6338: {
                                ct_AN = 0 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_6342: {
                                        TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                        let fresh18 = &raw mut *(*(*CGlobals::OLPpo
                                            .offset(direction as isize))
                                        .offset(order as isize))
                                        .offset(ct_AN as isize);
                                        *fresh18 =
                                            malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (*CGlobals::FNAN.offset(ct_AN as isize)
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_6345: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                                'port_c_scope_6349: {
                                                    let fresh19 =
                                                        &raw mut *(*(*(*CGlobals::OLPpo
                                                            .offset(direction as isize))
                                                        .offset(order as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize);
                                                    *fresh19 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(TNO1 as size_t),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    if ct_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_6398: {
                                                            TNO2 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_6399: {
                                                            Gh_AN = *(*CGlobals::natn
                                                                .offset(ct_AN as isize))
                                                            .offset(h_AN as isize);
                                                            TNO2 = *CGlobals::Total_NumOrbs
                                                                .offset(Gh_AN as isize);
                                                        }
                                                    }
                                                    'port_c_scope_6352: {
                                                        Port_Input_statics::i =
                                                            0 as ::core::ffi::c_int;
                                                        while Port_Input_statics::i < TNO1 {
                                                            'port_c_scope_6356: {
                                                                let fresh20 =
                                                                    &raw mut *(*(*(*(*CGlobals::OLPpo.offset(
                                                                        direction as isize,
                                                                    ))
                                                                    .offset(order as isize))
                                                                    .offset(ct_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(Port_Input_statics::i as isize);
                                                                *fresh20 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(
                                                                            TNO2 as size_t,
                                                                        ),
                                                                )
                                                                    as *mut ::core::ffi::c_double;
                                                            }
                                                            Port_Input_statics::i += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                    }
                                    ct_AN += 1;
                                }
                            }
                        }
                        order += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    CGlobals::OLPmo = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3492: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_6126: {
                let fresh21 = &raw mut *CGlobals::OLPmo.offset(direction as isize);
                *fresh21 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_6128: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_6132: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            let fresh22 = &raw mut *(*CGlobals::OLPmo.offset(direction as isize))
                                .offset(ct_AN as isize);
                            *fresh22 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(ct_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_6135: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_6139: {
                                        let fresh23 = &raw mut *(*(*CGlobals::OLPmo
                                            .offset(direction as isize))
                                        .offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh23 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(TNO1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        if ct_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_6184: {
                                                TNO2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_6185: {
                                                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                                    .offset(h_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                            }
                                        }
                                        'port_c_scope_6142: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_6146: {
                                                    let fresh24 =
                                                        &raw mut *(*(*(*CGlobals::OLPmo
                                                            .offset(direction as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(Port_Input_statics::i as isize);
                                                    *fresh24 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(TNO2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    CGlobals::DM = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3494: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_5917: {
                let fresh25 = &raw mut *CGlobals::DM.offset(spin as isize);
                *fresh25 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_5919: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_5923: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            let fresh26 = &raw mut *(*CGlobals::DM.offset(spin as isize))
                                .offset(ct_AN as isize);
                            *fresh26 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(ct_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_5926: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_5930: {
                                        let fresh27 = &raw mut *(*(*CGlobals::DM
                                            .offset(spin as isize))
                                        .offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh27 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(TNO1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        if ct_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_5975: {
                                                TNO2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_5976: {
                                                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                                    .offset(h_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                            }
                                        }
                                        'port_c_scope_5933: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_5937: {
                                                    let fresh28 = &raw mut *(*(*(*CGlobals::DM
                                                        .offset(spin as isize))
                                                    .offset(ct_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(Port_Input_statics::i as isize);
                                                    *fresh28 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(TNO2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    CGlobals::iDM = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(2 as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3496: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_5712: {
                let fresh29 = &raw mut *CGlobals::iDM.offset(spin as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_5714: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_5718: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            let fresh30 = &raw mut *(*CGlobals::iDM.offset(spin as isize))
                                .offset(ct_AN as isize);
                            *fresh30 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(ct_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_5721: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_5725: {
                                        let fresh31 = &raw mut *(*(*CGlobals::iDM
                                            .offset(spin as isize))
                                        .offset(ct_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh31 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(TNO1 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        if ct_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_5771: {
                                                TNO2 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_5772: {
                                                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                                    .offset(h_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                            }
                                        }
                                        'port_c_scope_5728: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_5732: {
                                                    let fresh32 = &raw mut *(*(*(*CGlobals::iDM
                                                        .offset(spin as isize))
                                                    .offset(ct_AN as isize))
                                                    .offset(h_AN as isize))
                                                    .offset(Port_Input_statics::i as isize);
                                                    *fresh32 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(TNO2 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_3497: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_5489: {
                'port_c_scope_5490: {
                    ct_AN = 1 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_5494: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_5496: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_5500: {
                                        Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                            .offset(h_AN as isize);
                                        TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                        'port_c_scope_5503: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_5507: {
                                                    FREAD!(
                                                        *(*(*(*CGlobals::Hks
                                                            .offset(spin as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(Port_Input_statics::i as isize),
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        ),
                                                        TNO2,
                                                        fp,
                                                    );
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_5259: {
            'port_c_scope_5260: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 3 as ::core::ffi::c_int {
                    'port_c_scope_5264: {
                        'port_c_scope_5265: {
                            ct_AN = 1 as ::core::ffi::c_int;
                            while ct_AN <= CGlobals::atomnum {
                                'port_c_scope_5269: {
                                    TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                    'port_c_scope_5271: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                            'port_c_scope_5275: {
                                                Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                                    .offset(h_AN as isize);
                                                TNO2 =
                                                    *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                                'port_c_scope_5278: {
                                                    Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                                    while Port_Input_statics::i < TNO1 {
                                                        'port_c_scope_5282: {
                                                            FREAD!(
                                                                *(*(*(*CGlobals::iHks
                                                                    .offset(spin as isize))
                                                                .offset(ct_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(
                                                                    Port_Input_statics::i as isize
                                                                ),
                                                                ::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                ),
                                                                TNO2,
                                                                fp,
                                                            );
                                                        }
                                                        Port_Input_statics::i += 1;
                                                    }
                                                }
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                }
                                ct_AN += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    'port_c_scope_3499: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_5059: {
                TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                'port_c_scope_5061: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        'port_c_scope_5065: {
                            Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize)).offset(h_AN as isize);
                            TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                            'port_c_scope_5068: {
                                Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                while Port_Input_statics::i < TNO1 {
                                    'port_c_scope_5072: {
                                        FREAD!(
                                            *(*(*CGlobals::OLP.offset(ct_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(Port_Input_statics::i as isize),
                                            ::core::mem::size_of::<::core::ffi::c_double>(),
                                            TNO2,
                                            fp,
                                        );
                                    }
                                    Port_Input_statics::i += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            ct_AN += 1;
        }
    }
    'port_c_scope_3500: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_4813: {
                'port_c_scope_4814: {
                    order = 0 as ::core::ffi::c_int;
                    while order < CGlobals::order_max {
                        'port_c_scope_4818: {
                            'port_c_scope_4819: {
                                ct_AN = 1 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_4823: {
                                        TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                        'port_c_scope_4825: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                                'port_c_scope_4829: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(ct_AN as isize))
                                                    .offset(h_AN as isize);
                                                    TNO2 = *CGlobals::Total_NumOrbs
                                                        .offset(Gh_AN as isize);
                                                    'port_c_scope_4832: {
                                                        Port_Input_statics::i =
                                                            0 as ::core::ffi::c_int;
                                                        while Port_Input_statics::i < TNO1 {
                                                            'port_c_scope_4836: {
                                                                FREAD!(
                                                                    *(*(*(*(*CGlobals::OLPpo
                                                                        .offset(
                                                                            direction as isize
                                                                        ))
                                                                    .offset(order as isize))
                                                                    .offset(ct_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(
                                                                        Port_Input_statics::i
                                                                            as isize
                                                                    ),
                                                                    ::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    ),
                                                                    TNO2,
                                                                    fp,
                                                                );
                                                            }
                                                            Port_Input_statics::i += 1;
                                                        }
                                                    }
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                    }
                                    ct_AN += 1;
                                }
                            }
                        }
                        order += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    'port_c_scope_3501: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_4590: {
                'port_c_scope_4591: {
                    ct_AN = 1 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_4595: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_4597: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_4601: {
                                        Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                            .offset(h_AN as isize);
                                        TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                        'port_c_scope_4604: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_4608: {
                                                    FREAD!(
                                                        *(*(*(*CGlobals::OLPmo
                                                            .offset(direction as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(Port_Input_statics::i as isize),
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        ),
                                                        TNO2,
                                                        fp,
                                                    );
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            direction += 1;
        }
    }
    'port_c_scope_3502: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_4366: {
                'port_c_scope_4367: {
                    ct_AN = 1 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_4371: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_4373: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_4377: {
                                        Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                            .offset(h_AN as isize);
                                        TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                        'port_c_scope_4380: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_4384: {
                                                    FREAD!(
                                                        *(*(*(*CGlobals::DM
                                                            .offset(spin as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(Port_Input_statics::i as isize),
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        ),
                                                        TNO2,
                                                        fp,
                                                    );
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_3503: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_4129: {
                'port_c_scope_4130: {
                    ct_AN = 1 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_4134: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_4136: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_4140: {
                                        Gh_AN = *(*CGlobals::natn.offset(ct_AN as isize))
                                            .offset(h_AN as isize);
                                        TNO2 = *CGlobals::Total_NumOrbs.offset(Gh_AN as isize);
                                        'port_c_scope_4143: {
                                            Port_Input_statics::i = 0 as ::core::ffi::c_int;
                                            while Port_Input_statics::i < TNO1 {
                                                'port_c_scope_4147: {
                                                    FREAD!(
                                                        *(*(*(*CGlobals::iDM
                                                            .offset(spin as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(Port_Input_statics::i as isize),
                                                        ::core::mem::size_of::<::core::ffi::c_double>(
                                                        ),
                                                        TNO2,
                                                        fp,
                                                    );
                                                }
                                                Port_Input_statics::i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        ct_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    FREAD!(
        &raw mut i_vec as *mut ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>(),
        1,
        fp,
    );
    CGlobals::Solver = i_vec[0 as ::core::ffi::c_int as usize];
    FREAD!(
        &raw mut d_vec as *mut ::core::ffi::c_double,
        ::core::mem::size_of::<::core::ffi::c_double>(),
        10,
        fp,
    );
    CGlobals::ChemP = d_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::E_Temp = d_vec[1 as ::core::ffi::c_int as usize];
    CGlobals::dipole_moment_core[1 as ::core::ffi::c_int as usize] =
        d_vec[2 as ::core::ffi::c_int as usize];
    CGlobals::dipole_moment_core[2 as ::core::ffi::c_int as usize] =
        d_vec[3 as ::core::ffi::c_int as usize];
    CGlobals::dipole_moment_core[3 as ::core::ffi::c_int as usize] =
        d_vec[4 as ::core::ffi::c_int as usize];
    CGlobals::dipole_moment_background[1 as ::core::ffi::c_int as usize] =
        d_vec[5 as ::core::ffi::c_int as usize];
    CGlobals::dipole_moment_background[2 as ::core::ffi::c_int as usize] =
        d_vec[6 as ::core::ffi::c_int as usize];
    CGlobals::dipole_moment_background[3 as ::core::ffi::c_int as usize] =
        d_vec[7 as ::core::ffi::c_int as usize];
    CGlobals::Valence_Electrons = d_vec[8 as ::core::ffi::c_int as usize] as ::core::ffi::c_int;
    CGlobals::Total_SpinS = d_vec[9 as ::core::ffi::c_int as usize];
    FREAD!(
        &raw mut i_vec as *mut ::core::ffi::c_int,
        ::core::mem::size_of::<::core::ffi::c_int>(),
        1,
        fp,
    );
    num_lines = i_vec[0 as ::core::ffi::c_int as usize];
    sprintf(
        &raw mut makeinp as *mut ::core::ffi::c_char,
        b"temporal_12345.input\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp_makeinp = fopen(
        &raw mut makeinp as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_makeinp != NULL.cast() {
        'port_c_scope_3522: {
            setvbuf(
                fp_makeinp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            'port_c_scope_3524: {
                Port_Input_statics::i = 1 as ::core::ffi::c_int;
                while Port_Input_statics::i <= num_lines {
                    'port_c_scope_3535: {
                        FREAD!(
                            &raw mut strg as *mut ::core::ffi::c_char,
                            ::core::mem::size_of::<::core::ffi::c_char>(),
                            MAX_LINE_SIZE,
                            fp,
                        );
                        fprintf(
                            fp_makeinp,
                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut strg as *mut ::core::ffi::c_char,
                        );
                    }
                    Port_Input_statics::i += 1;
                }
            }
            fclose(fp_makeinp);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn free_scfout() {
    let mut Rn: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut TNO1: ::core::ffi::c_int = 0;
    let mut order: ::core::ffi::c_int = 0;
    let mut direction: ::core::ffi::c_int = 0;
    'port_c_scope_9643: {
        Rn = 0 as ::core::ffi::c_int;
        while Rn <= CGlobals::TCpyCell {
            'port_c_scope_10789: {
                free(*CGlobals::atv.offset(Rn as isize) as *mut ::core::ffi::c_void);
            }
            Rn += 1;
        }
    }
    free(CGlobals::atv as *mut ::core::ffi::c_void);
    'port_c_scope_9645: {
        Rn = 0 as ::core::ffi::c_int;
        while Rn <= CGlobals::TCpyCell {
            'port_c_scope_10759: {
                free(*CGlobals::atv_ijk.offset(Rn as isize) as *mut ::core::ffi::c_void);
            }
            Rn += 1;
        }
    }
    free(CGlobals::atv_ijk as *mut ::core::ffi::c_void);
    'port_c_scope_9647: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_10730: {
                free(*CGlobals::natn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::natn as *mut ::core::ffi::c_void);
    'port_c_scope_9649: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_10701: {
                free(*CGlobals::ncn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::ncn as *mut ::core::ffi::c_void);
    'port_c_scope_9651: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_10669: {
                free(*CGlobals::Gxyz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Gxyz as *mut ::core::ffi::c_void);
    'port_c_scope_9653: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_10531: {
                'port_c_scope_10532: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_10547: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_10549: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_10568: {
                                        'port_c_scope_10569: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < TNO1 {
                                                'port_c_scope_10592: {
                                                    free(
                                                        *(*(*(*CGlobals::Hks
                                                            .offset(spin as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::Hks.offset(spin as isize))
                                                .offset(ct_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::Hks.offset(spin as isize)).offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        ct_AN += 1;
                    }
                }
                free(*CGlobals::Hks.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CGlobals::Hks as *mut ::core::ffi::c_void);
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_10379: {
            'port_c_scope_10380: {
                spin = 0 as ::core::ffi::c_int;
                while spin < 3 as ::core::ffi::c_int {
                    'port_c_scope_10391: {
                        'port_c_scope_10392: {
                            ct_AN = 0 as ::core::ffi::c_int;
                            while ct_AN <= CGlobals::atomnum {
                                'port_c_scope_10407: {
                                    TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                    'port_c_scope_10409: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                            'port_c_scope_10428: {
                                                'port_c_scope_10429: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < TNO1 {
                                                        'port_c_scope_10452: {
                                                            free(
                                                                *(*(*(*CGlobals::iHks
                                                                    .offset(spin as isize))
                                                                .offset(ct_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::iHks.offset(spin as isize))
                                                        .offset(ct_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::iHks.offset(spin as isize))
                                            .offset(ct_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                ct_AN += 1;
                            }
                        }
                        free(*CGlobals::iHks.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::iHks as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_9656: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_10285: {
                TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                'port_c_scope_10287: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                        'port_c_scope_10302: {
                            'port_c_scope_10303: {
                                i = 0 as ::core::ffi::c_int;
                                while i < TNO1 {
                                    'port_c_scope_10322: {
                                        free(
                                            *(*(*CGlobals::OLP.offset(ct_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLP.offset(ct_AN as isize)).offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::OLP.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::OLP as *mut ::core::ffi::c_void);
    'port_c_scope_9658: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_10107: {
                'port_c_scope_10108: {
                    order = 0 as ::core::ffi::c_int;
                    while order < CGlobals::order_max {
                        'port_c_scope_10123: {
                            'port_c_scope_10124: {
                                ct_AN = 0 as ::core::ffi::c_int;
                                while ct_AN <= CGlobals::atomnum {
                                    'port_c_scope_10144: {
                                        TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                                        'port_c_scope_10146: {
                                            h_AN = 0 as ::core::ffi::c_int;
                                            while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                                'port_c_scope_10169: {
                                                    'port_c_scope_10170: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < TNO1 {
                                                            'port_c_scope_10197: {
                                                                free(
                                                                    *(*(*(*(*CGlobals::OLPpo
                                                                        .offset(
                                                                            direction as isize,
                                                                        ))
                                                                    .offset(order as isize))
                                                                    .offset(ct_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*CGlobals::OLPpo
                                                            .offset(direction as isize))
                                                        .offset(order as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                h_AN += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::OLPpo.offset(direction as isize))
                                                .offset(order as isize))
                                            .offset(ct_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    ct_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPpo.offset(direction as isize))
                                    .offset(order as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        order += 1;
                    }
                }
                free(*CGlobals::OLPpo.offset(direction as isize) as *mut ::core::ffi::c_void);
            }
            direction += 1;
        }
    }
    free(CGlobals::OLPpo as *mut ::core::ffi::c_void);
    'port_c_scope_9660: {
        direction = 0 as ::core::ffi::c_int;
        while direction < 3 as ::core::ffi::c_int {
            'port_c_scope_9969: {
                'port_c_scope_9970: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_9986: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_9988: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_10007: {
                                        'port_c_scope_10008: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < TNO1 {
                                                'port_c_scope_10031: {
                                                    free(
                                                        *(*(*(*CGlobals::OLPmo
                                                            .offset(direction as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::OLPmo.offset(direction as isize))
                                                .offset(ct_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::OLPmo.offset(direction as isize))
                                    .offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        ct_AN += 1;
                    }
                }
                free(*CGlobals::OLPmo.offset(direction as isize) as *mut ::core::ffi::c_void);
            }
            direction += 1;
        }
    }
    free(CGlobals::OLPmo as *mut ::core::ffi::c_void);
    'port_c_scope_9662: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_9831: {
                'port_c_scope_9832: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_9847: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_9849: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_9868: {
                                        'port_c_scope_9869: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < TNO1 {
                                                'port_c_scope_9892: {
                                                    free(
                                                        *(*(*(*CGlobals::DM.offset(spin as isize))
                                                            .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::DM.offset(spin as isize))
                                                .offset(ct_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::DM.offset(spin as isize)).offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        ct_AN += 1;
                    }
                }
                free(*CGlobals::DM.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CGlobals::DM as *mut ::core::ffi::c_void);
    'port_c_scope_9664: {
        spin = 0 as ::core::ffi::c_int;
        while spin < 2 as ::core::ffi::c_int {
            'port_c_scope_9689: {
                'port_c_scope_9690: {
                    ct_AN = 0 as ::core::ffi::c_int;
                    while ct_AN <= CGlobals::atomnum {
                        'port_c_scope_9706: {
                            TNO1 = *CGlobals::Total_NumOrbs.offset(ct_AN as isize);
                            'port_c_scope_9708: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(ct_AN as isize) {
                                    'port_c_scope_9728: {
                                        'port_c_scope_9729: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < TNO1 {
                                                'port_c_scope_9753: {
                                                    free(
                                                        *(*(*(*CGlobals::iDM
                                                            .offset(spin as isize))
                                                        .offset(ct_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(
                                            *(*(*CGlobals::iDM.offset(spin as isize))
                                                .offset(ct_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::iDM.offset(spin as isize)).offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        ct_AN += 1;
                    }
                }
                free(*CGlobals::iDM.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(CGlobals::iDM as *mut ::core::ffi::c_void);
    free(CGlobals::Total_NumOrbs as *mut ::core::ffi::c_void);
    free(CGlobals::FNAN as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{ompi_predefined_communicator_t, FILE};
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    #[no_mangle]
    pub static mut atomnum: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Catomnum: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Latomnum: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Ratomnum: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut SpinP_switch: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut TCpyCell: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Solver: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut ChemP: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut Valence_Electrons: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut Total_SpinS: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut E_Temp: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut Total_NumOrbs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut FNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut natn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut ncn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut atv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut atv_ijk: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    #[no_mangle]
    pub static mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    #[no_mangle]
    pub static mut Gxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut DM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut dipole_moment_core: [::core::ffi::c_double; 4] = [0.; 4];
    #[no_mangle]
    pub static mut version: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut order_max: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut cc_vec: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut dipole_moment_background: [::core::ffi::c_double; 4] = [0.; 4];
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
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
