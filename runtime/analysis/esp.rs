// Original source: source/esp.c.
// /**********************************************************************
//   esp.c:
//
//      esp.c is a routine to calculate electrostatic potential (ESP).
//      This code follows GNU-GPL.
//
//      usage:  ./esp name -c 0 -s 1.4 2.0
//
//        Note: name.out and name.vhart.cube must be in the same directory.
//
//        -c      constraint parameter
//                '-c 0' means charge conservation
//                '-c 1' means charge and dipole moment conservation
//        -s      scale factors for vdw radius
//                '-s 1.4 2.0' means that 1.4 and 2.0 are 1st and 2nd scale factors
//
//      ref
//        U.C.Singh and P.A.Kollman, J.Comp.Chem. 5,129(1984)
//        L.E.Chirlian and M.M.Francl, J.Com.Chem. 8, 894(1987)
//        B.H.Besler, K.M.Merz Jr. and P.A.Kollman, J.Comp.Chem.11,431(1990)
//
//     van der Waals radii were taken from a website, WebElements
//                                          ( http://www.webelements.com ).
//
//   Log of esp.c:
//
//      4/Feb/2004  Released by T.Ozaki
//     25/Sep/2004  local ESP scheme added by T.Ozaki
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn atof(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn dgesv_(
        n: *mut INTEGER,
        nrhs: *mut INTEGER,
        a: *mut ::core::ffi::c_double,
        lda: *mut INTEGER,
        ipiv: *mut INTEGER,
        b: *mut ::core::ffi::c_double,
        ldb: *mut INTEGER,
        info: *mut INTEGER,
    ) -> ::core::ffi::c_int;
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
pub type INTEGER = ::core::ffi::c_int;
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
pub const MaxRn1: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MaxRn2: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const MaxRn3: ::core::ffi::c_int = 1 as ::core::ffi::c_int;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const AU2Debye: ::core::ffi::c_double = 2.54174776f64;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    static mut i: ::core::ffi::c_int = 0;
    static mut po_MK: ::core::ffi::c_int = 0;
    static mut file: [[::core::ffi::c_char; 100]; 20] = [[0; 100]; 20];
    static mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char; 20];
    printf(
        b"\n******************************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"******************************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b" esp: effective charges by a ESP fitting method\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b" Copyright (C), 2004-2026, Taisuke Ozaki \n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(
        b" This is free software, and you are welcome to         \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b" redistribute it under the constitution of the GNU-GPL.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"******************************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"******************************************************************\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    CGlobals::po_c = 0 as ::core::ffi::c_int;
    CGlobals::po_s = 0 as ::core::ffi::c_int;
    CGlobals::po_l = 0 as ::core::ffi::c_int;
    'port_c_scope_15596: {
        i = 1 as ::core::ffi::c_int;
        while i < argc {
            'port_c_scope_16100: {
                if strcmp(
                    *argv.offset(i as isize),
                    b"-c\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_16154: {
                        CGlobals::po_c = 1 as ::core::ffi::c_int;
                        CGlobals::c_i = i;
                    }
                }
                if strcmp(
                    *argv.offset(i as isize),
                    b"-s\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_16130: {
                        CGlobals::po_s = 1 as ::core::ffi::c_int;
                        CGlobals::s_i = i;
                    }
                }
                if strcmp(
                    *argv.offset(i as isize),
                    b"-l\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_16105: {
                        CGlobals::po_l = 1 as ::core::ffi::c_int;
                        CGlobals::l_i = i;
                    }
                }
            }
            i += 1;
        }
    }
    if CGlobals::po_c == 0 as ::core::ffi::c_int
        && CGlobals::po_s == 0 as ::core::ffi::c_int
        && CGlobals::po_l == 0 as ::core::ffi::c_int
    {
        'port_c_scope_16066: {
            if argc != 2 as ::core::ffi::c_int {
                'port_c_scope_16069: {
                    printf(b"Invalid argument\n\0" as *const u8 as *const ::core::ffi::c_char);
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::po_c == 1 as ::core::ffi::c_int && CGlobals::po_s == 0 as ::core::ffi::c_int {
        'port_c_scope_16039: {
            if argc != 4 as ::core::ffi::c_int {
                'port_c_scope_16042: {
                    printf(b"Invalid argument\n\0" as *const u8 as *const ::core::ffi::c_char);
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::po_c == 0 as ::core::ffi::c_int && CGlobals::po_s == 1 as ::core::ffi::c_int {
        'port_c_scope_16012: {
            if argc != 5 as ::core::ffi::c_int {
                'port_c_scope_16015: {
                    printf(b"Invalid argument\n\0" as *const u8 as *const ::core::ffi::c_char);
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::po_c == 1 as ::core::ffi::c_int && CGlobals::po_s == 1 as ::core::ffi::c_int {
        'port_c_scope_15985: {
            if argc != 7 as ::core::ffi::c_int {
                'port_c_scope_15988: {
                    printf(b"Invalid argument\n\0" as *const u8 as *const ::core::ffi::c_char);
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::po_l == 1 as ::core::ffi::c_int {
        'port_c_scope_15962: {
            if argc != 3 as ::core::ffi::c_int {
                'port_c_scope_15965: {
                    printf(b"Invalid argument\n\0" as *const u8 as *const ::core::ffi::c_char);
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::po_c == 1 as ::core::ffi::c_int {
        'port_c_scope_15893: {
            if strcmp(
                *argv.offset((CGlobals::c_i + 1 as ::core::ffi::c_int) as isize),
                b"0\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
                || strcmp(
                    *argv.offset((CGlobals::c_i + 1 as ::core::ffi::c_int) as isize),
                    b"1\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
            {
                'port_c_scope_15896: {
                    CGlobals::Modified_MK =
                        atoi(*argv.offset((CGlobals::c_i + 1 as ::core::ffi::c_int) as isize));
                }
            } else {
                'port_c_scope_15897: {
                    printf(b"Invalid value for -c\n\0" as *const u8 as *const ::core::ffi::c_char);
                    exit(1 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::po_s == 1 as ::core::ffi::c_int {
        'port_c_scope_15804: {
            CGlobals::scale1 =
                atof(*argv.offset((CGlobals::s_i + 1 as ::core::ffi::c_int) as isize));
            CGlobals::scale2 =
                atof(*argv.offset((CGlobals::s_i + 2 as ::core::ffi::c_int) as isize));
            if CGlobals::scale1 < 0.0f64 {
                'port_c_scope_15845: {
                    printf(
                        b"1st scale factor is negative.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::scale2 < 0.0f64 {
                'port_c_scope_15828: {
                    printf(
                        b"2nd scale factor is negative.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::scale2 <= CGlobals::scale1 {
                'port_c_scope_15811: {
                    printf(
                        b"2nd scale factor should be larger than 1st.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::po_l == 1 as ::core::ffi::c_int {
        'port_c_scope_15743: {
            sprintf(
                &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"%s.vhart.cube\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
            sprintf(
                &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
                b"%s.LESP\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
            read_vhart(
                &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            );
            LESP(
                &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::po_c == 0 as ::core::ffi::c_int {
        'port_c_scope_15734: {
            CGlobals::Modified_MK = 0 as ::core::ffi::c_int;
        }
    }
    if CGlobals::po_s == 0 as ::core::ffi::c_int {
        'port_c_scope_15721: {
            CGlobals::scale1 = 1.4f64;
            CGlobals::scale2 = 5.0f64;
        }
    }
    sprintf(
        &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.out\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
    );
    sprintf(
        &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"%s.vhart.cube\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
    );
    s_vec[0 as ::core::ffi::c_int as usize] = b"Constraint: charge \0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] = b"Constraint: charge + dipole moment\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    printf(
        b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        s_vec[CGlobals::Modified_MK as usize],
    );
    printf(
        b"Scale factors for vdw radius %10.5f %10.5f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::scale1,
        CGlobals::scale2,
    );
    read_input(
        &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
    );
    read_vhart(
        &raw mut *(&raw mut file as *mut [::core::ffi::c_char; 100])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
    );
    set_vdw();
    find_grids();
    calc_esp();
    return 0;
}
pub unsafe extern "C" fn LESP(mut file: *mut ::core::ffi::c_char) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut EZ0: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut EZ: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut A2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut x: ::core::ffi::c_double = 0.;
    static mut y: ::core::ffi::c_double = 0.;
    static mut z: ::core::ffi::c_double = 0.;
    static mut tdp: ::core::ffi::c_double = 0.;
    static mut dpx: ::core::ffi::c_double = 0.;
    static mut dpy: ::core::ffi::c_double = 0.;
    static mut dpz: ::core::ffi::c_double = 0.;
    static mut fp: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
    static mut ctmp1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    static mut N: INTEGER = 0;
    static mut NRHS: INTEGER = 0;
    static mut LDA: INTEGER = 0;
    static mut IPIV: *mut INTEGER = ::core::ptr::null::<INTEGER>() as *mut INTEGER;
    static mut LDB: INTEGER = 0;
    static mut INFO: INTEGER = 0;
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    printf(
        b"Effective charge estimated by a local ESP method\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    fp = fopen(file, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_14667: {
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::atomnum,
            );
            EZ0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            EZ = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            A = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_14684: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum + 10 as ::core::ffi::c_int {
                    'port_c_scope_15285: {
                        let fresh14 = &raw mut *A.offset(i as isize);
                        *fresh14 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            A2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t)
                    .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_14686: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum {
                    'port_c_scope_15223: {
                        fscanf(
                            fp,
                            b"%d %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            EZ0.offset(i as isize) as *mut ::core::ffi::c_double,
                        );
                        *EZ.offset(i as isize) = *EZ0.offset(i as isize);
                    }
                    i += 1;
                }
            }
            'port_c_scope_14687: {
                i = 1 as ::core::ffi::c_int;
                while i < CGlobals::atomnum + 10 as ::core::ffi::c_int {
                    'port_c_scope_15180: {
                        'port_c_scope_15181: {
                            j = 1 as ::core::ffi::c_int;
                            while j < CGlobals::atomnum + 10 as ::core::ffi::c_int {
                                'port_c_scope_15185: {
                                    *(*A.offset(i as isize)).offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_14688: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_15128: {
                        *(*A.offset(i as isize)).offset(i as isize) = 2.0f64;
                        *(*A.offset(i as isize))
                            .offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize) =
                            1.0f64;
                        *(*A.offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize))
                            .offset(i as isize) = 1.0f64;
                    }
                    i += 1;
                }
            }
            i = 0 as ::core::ffi::c_int;
            'port_c_scope_14690: {
                k = 1 as ::core::ffi::c_int;
                while k <= CGlobals::atomnum + 1 as ::core::ffi::c_int {
                    'port_c_scope_15072: {
                        'port_c_scope_15073: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum + 1 as ::core::ffi::c_int {
                                'port_c_scope_15077: {
                                    *A2.offset(i as isize) =
                                        *(*A.offset(j as isize)).offset(k as isize);
                                    i += 1;
                                }
                                j += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            N = (CGlobals::atomnum + 1 as ::core::ffi::c_int) as INTEGER;
            NRHS = 1 as ::core::ffi::c_int as INTEGER;
            LDA = N;
            LDB = N;
            IPIV = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(N as size_t))
                as *mut INTEGER;
            dgesv_(
                &raw mut N,
                &raw mut NRHS,
                A2,
                &raw mut LDA,
                IPIV,
                EZ,
                &raw mut LDB,
                &raw mut INFO,
            );
            if INFO == 0 as ::core::ffi::c_int {
                'port_c_scope_14995: {
                    printf(b"Success\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            } else {
                'port_c_scope_14996: {
                    printf(
                        b"Failure: linear dependent\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"                                   without       with charge conservation\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_14700: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum {
                    'port_c_scope_14952: {
                        printf(
                            b"  Atom=%4d  Local ESP Charge= %12.8f  %12.8f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *EZ0.offset(i as isize),
                            *EZ.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            fclose(fp);
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            dpx = 0.0f64;
            dpy = 0.0f64;
            dpz = 0.0f64;
            'port_c_scope_14706: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_14832: {
                        x = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        y = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        z = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                        dpx +=
                            AU2Debye * *EZ.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) * x;
                        dpy +=
                            AU2Debye * *EZ.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) * y;
                        dpz +=
                            AU2Debye * *EZ.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) * z;
                    }
                    ct_AN += 1;
                }
            }
            tdp = sqrt(dpx * dpx + dpy * dpy + dpz * dpz);
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  Magnitude of dipole moment %15.10f (Debye)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                tdp,
            );
            printf(
                b"  Component x y z  %15.10f %15.10f %15.10f\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                dpx,
                dpy,
                dpz,
            );
            free(IPIV as *mut ::core::ffi::c_void);
            free(EZ0 as *mut ::core::ffi::c_void);
            free(EZ as *mut ::core::ffi::c_void);
            'port_c_scope_14714: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum + 10 as ::core::ffi::c_int {
                    'port_c_scope_14734: {
                        free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(A as *mut ::core::ffi::c_void);
            free(A2 as *mut ::core::ffi::c_void);
        }
    } else {
        'port_c_scope_14668: {
            printf(
                b"Failure of reading LESP file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn calc_esp() {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut n1: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut n3: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut spe: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut k: ::core::ffi::c_int = 0;
    static mut Rn1: ::core::ffi::c_int = 0;
    static mut Rn2: ::core::ffi::c_int = 0;
    static mut Rn3: ::core::ffi::c_int = 0;
    static mut num_grid: ::core::ffi::c_int = 0;
    static mut sum0: ::core::ffi::c_double = 0.;
    static mut sum1: ::core::ffi::c_double = 0.;
    static mut rij: ::core::ffi::c_double = 0.;
    static mut rik: ::core::ffi::c_double = 0.;
    static mut cx: ::core::ffi::c_double = 0.;
    static mut cy: ::core::ffi::c_double = 0.;
    static mut cz: ::core::ffi::c_double = 0.;
    static mut bik: ::core::ffi::c_double = 0.;
    static mut bij: ::core::ffi::c_double = 0.;
    static mut x: ::core::ffi::c_double = 0.;
    static mut y: ::core::ffi::c_double = 0.;
    static mut z: ::core::ffi::c_double = 0.;
    static mut dif: ::core::ffi::c_double = 0.;
    static mut total_diff: ::core::ffi::c_double = 0.;
    static mut GridVol: ::core::ffi::c_double = 0.;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut dpx: ::core::ffi::c_double = 0.;
    static mut dpy: ::core::ffi::c_double = 0.;
    static mut dpz: ::core::ffi::c_double = 0.;
    static mut tdp: ::core::ffi::c_double = 0.;
    static mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    static mut A: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut A2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    static mut N: INTEGER = 0;
    static mut NRHS: INTEGER = 0;
    static mut LDA: INTEGER = 0;
    static mut IPIV: *mut INTEGER = ::core::ptr::null::<INTEGER>() as *mut INTEGER;
    static mut LDB: INTEGER = 0;
    static mut INFO: INTEGER = 0;
    num_grid = 0 as ::core::ffi::c_int;
    'port_c_scope_12398: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < CGlobals::Ngrid1 {
            'port_c_scope_14591: {
                'port_c_scope_14592: {
                    n2 = 0 as ::core::ffi::c_int;
                    while n2 < CGlobals::Ngrid2 {
                        'port_c_scope_14596: {
                            'port_c_scope_14597: {
                                n3 = 0 as ::core::ffi::c_int;
                                while n3 < CGlobals::Ngrid3 {
                                    'port_c_scope_14601: {
                                        if *(*(*CGlobals::grid_flag.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize)
                                            == 1 as ::core::ffi::c_int
                                        {
                                            num_grid += 1;
                                        }
                                    }
                                    n3 += 1;
                                }
                            }
                        }
                        n2 += 1;
                    }
                }
            }
            n1 += 1;
        }
    }
    printf(
        b"Number of grids in a van der Waals shell = %2d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        num_grid,
    );
    Cross_Product(
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    GridVol = fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    ));
    printf(
        b"Volume per grid = %15.10f (Bohr^3)\n\0" as *const u8 as *const ::core::ffi::c_char,
        GridVol,
    );
    A = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12404: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum + 10 as ::core::ffi::c_int {
            'port_c_scope_14323: {
                let fresh13 = &raw mut *A.offset(i as isize);
                *fresh13 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_14325: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 10 as ::core::ffi::c_int {
                        *(*A.offset(i as isize)).offset(j as isize) = 0.0f64;
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    A2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t)
            .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    B = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 10 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_12407: {
        j = 1 as ::core::ffi::c_int;
        while j <= CGlobals::atomnum {
            'port_c_scope_13735: {
                'port_c_scope_13736: {
                    k = 1 as ::core::ffi::c_int;
                    while k <= CGlobals::atomnum {
                        'port_c_scope_13740: {
                            sum0 = 0.0f64;
                            sum1 = 0.0f64;
                            'port_c_scope_13743: {
                                n1 = 0 as ::core::ffi::c_int;
                                while n1 < CGlobals::Ngrid1 {
                                    'port_c_scope_13778: {
                                        'port_c_scope_13779: {
                                            n2 = 0 as ::core::ffi::c_int;
                                            while n2 < CGlobals::Ngrid2 {
                                                'port_c_scope_13783: {
                                                    'port_c_scope_13784: {
                                                        n3 = 0 as ::core::ffi::c_int;
                                                        while n3 < CGlobals::Ngrid3 {
                                                            'port_c_scope_13788: {
                                                                if *(*(*CGlobals::grid_flag
                                                                    .offset(n1 as isize))
                                                                .offset(n2 as isize))
                                                                .offset(n3 as isize)
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_13791: {
                                                                        x = *(*(*CGlobals::X_grid
                                                                            .offset(n1 as isize))
                                                                        .offset(n2 as isize))
                                                                        .offset(n3 as isize);
                                                                        y = *(*(*CGlobals::Y_grid
                                                                            .offset(n1 as isize))
                                                                        .offset(n2 as isize))
                                                                        .offset(n3 as isize);
                                                                        z = *(*(*CGlobals::Z_grid
                                                                            .offset(n1 as isize))
                                                                        .offset(n2 as isize))
                                                                        .offset(n3 as isize);
                                                                        bij = 0.0f64;
                                                                        bik = 0.0f64;
                                                                        'port_c_scope_13797: {
                                                                            Rn1 = -MaxRn1;
                                                                            while Rn1 <= MaxRn1 {
                                                                                'port_c_scope_13837: {
                                                                                    'port_c_scope_13838: {
                                                                                        Rn2 =
                                                                                            -MaxRn2;
                                                                                        while Rn2 <= MaxRn2 {
                                                                                            'port_c_scope_13842: {
                                                                                                'port_c_scope_13843: {
                                                                                                    Rn3 = -MaxRn3;
                                                                                                    while Rn3 <= MaxRn3 {
                                                                                                        'port_c_scope_13847: {
                                                                                                            cx = Rn1 as ::core::ffi::c_double
                                                                                                                * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                                                                                + Rn2 as ::core::ffi::c_double
                                                                                                                    * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                        as usize][1 as ::core::ffi::c_int as usize]
                                                                                                                + Rn3 as ::core::ffi::c_double
                                                                                                                    * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                        as usize][1 as ::core::ffi::c_int as usize];
                                                                                                            cy = Rn1 as ::core::ffi::c_double
                                                                                                                * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                    as usize][2 as ::core::ffi::c_int as usize]
                                                                                                                + Rn2 as ::core::ffi::c_double
                                                                                                                    * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                        as usize][2 as ::core::ffi::c_int as usize]
                                                                                                                + Rn3 as ::core::ffi::c_double
                                                                                                                    * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                        as usize][2 as ::core::ffi::c_int as usize];
                                                                                                            cz = Rn1 as ::core::ffi::c_double
                                                                                                                * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                                                    as usize][3 as ::core::ffi::c_int as usize]
                                                                                                                + Rn2 as ::core::ffi::c_double
                                                                                                                    * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                                        as usize][3 as ::core::ffi::c_int as usize]
                                                                                                                + Rn3 as ::core::ffi::c_double
                                                                                                                    * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                                        as usize][3 as ::core::ffi::c_int as usize];
                                                                                                            dx = x
                                                                                                                - (*(*CGlobals::Gxyz.offset(j as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize) + cx);
                                                                                                            dy = y
                                                                                                                - (*(*CGlobals::Gxyz.offset(j as isize))
                                                                                                                    .offset(2 as ::core::ffi::c_int as isize) + cy);
                                                                                                            dz = z
                                                                                                                - (*(*CGlobals::Gxyz.offset(j as isize))
                                                                                                                    .offset(3 as ::core::ffi::c_int as isize) + cz);
                                                                                                            rij = sqrt(dx * dx + dy * dy + dz * dz);
                                                                                                            bij += 1.0f64 / rij;
                                                                                                            dx = x
                                                                                                                - (*(*CGlobals::Gxyz.offset(k as isize))
                                                                                                                    .offset(1 as ::core::ffi::c_int as isize) + cx);
                                                                                                            dy = y
                                                                                                                - (*(*CGlobals::Gxyz.offset(k as isize))
                                                                                                                    .offset(2 as ::core::ffi::c_int as isize) + cy);
                                                                                                            dz = z
                                                                                                                - (*(*CGlobals::Gxyz.offset(k as isize))
                                                                                                                    .offset(3 as ::core::ffi::c_int as isize) + cz);
                                                                                                            rik = sqrt(dx * dx + dy * dy + dz * dz);
                                                                                                            bik += 1.0f64 / rik;
                                                                                                        }
                                                                                                        Rn3 += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            Rn2 += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                Rn1 += 1;
                                                                            }
                                                                        }
                                                                        sum0 += bij * bik;
                                                                        if j == 1
                                                                            as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_13801: {
                                                                                sum1 -=
                                                                                    *(*(*CGlobals::VHart
                                                                                        .offset(
                                                                                        n1 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        n2 as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        n3 as isize,
                                                                                    ) * bik;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            n3 += 1;
                                                        }
                                                    }
                                                }
                                                n2 += 1;
                                            }
                                        }
                                    }
                                    n1 += 1;
                                }
                            }
                            *(*A.offset(j as isize)).offset(k as isize) = sum0;
                            if j == 1 as ::core::ffi::c_int {
                                *B.offset((k - 1 as ::core::ffi::c_int) as isize) = sum1;
                            }
                        }
                        k += 1;
                    }
                }
            }
            j += 1;
        }
    }
    if CGlobals::Modified_MK == 0 as ::core::ffi::c_int {
        'port_c_scope_13091: {
            'port_c_scope_13496: {
                k = 1 as ::core::ffi::c_int;
                while k <= CGlobals::atomnum {
                    'port_c_scope_13692: {
                        *(*A.offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize))
                            .offset(k as isize) = 1.0f64;
                        *(*A.offset(k as isize))
                            .offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize) =
                            1.0f64;
                    }
                    k += 1;
                }
            }
            *(*A.offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize))
                .offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize) = 0.0f64;
            *B.offset(CGlobals::atomnum as isize) = 0.0f64;
            i = 0 as ::core::ffi::c_int;
            'port_c_scope_13500: {
                k = 1 as ::core::ffi::c_int;
                while k <= CGlobals::atomnum + 1 as ::core::ffi::c_int {
                    'port_c_scope_13616: {
                        'port_c_scope_13617: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum + 1 as ::core::ffi::c_int {
                                'port_c_scope_13621: {
                                    *A2.offset(i as isize) =
                                        *(*A.offset(j as isize)).offset(k as isize);
                                    i += 1;
                                }
                                j += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            N = (CGlobals::atomnum + 1 as ::core::ffi::c_int) as INTEGER;
            NRHS = 1 as ::core::ffi::c_int as INTEGER;
            LDA = N;
            LDB = N;
            IPIV = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(N as size_t))
                as *mut INTEGER;
            dgesv_(
                &raw mut N,
                &raw mut NRHS,
                A2,
                &raw mut LDA,
                IPIV,
                B,
                &raw mut LDB,
                &raw mut INFO,
            );
            if INFO == 0 as ::core::ffi::c_int {
                'port_c_scope_13544: {
                    printf(b"Success\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            } else {
                'port_c_scope_13545: {
                    printf(
                        b"Failure: linear dependent\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_13509: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum {
                    'port_c_scope_13513: {
                        printf(
                            b"  Atom=%4d  Fitting Effective Charge=%15.11f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *B.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    } else if CGlobals::Modified_MK == 1 as ::core::ffi::c_int {
        'port_c_scope_13094: {
            'port_c_scope_13095: {
                k = 1 as ::core::ffi::c_int;
                while k <= CGlobals::atomnum {
                    'port_c_scope_13323: {
                        *(*A.offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize))
                            .offset(k as isize) = 1.0f64;
                        *(*A.offset(k as isize))
                            .offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize) =
                            1.0f64;
                        *(*A.offset((CGlobals::atomnum + 2 as ::core::ffi::c_int) as isize))
                            .offset(k as isize) = *(*CGlobals::Gxyz.offset(k as isize))
                            .offset(1 as ::core::ffi::c_int as isize);
                        *(*A.offset((CGlobals::atomnum + 3 as ::core::ffi::c_int) as isize))
                            .offset(k as isize) = *(*CGlobals::Gxyz.offset(k as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                        *(*A.offset((CGlobals::atomnum + 4 as ::core::ffi::c_int) as isize))
                            .offset(k as isize) = *(*CGlobals::Gxyz.offset(k as isize))
                            .offset(3 as ::core::ffi::c_int as isize);
                        *(*A.offset(k as isize))
                            .offset((CGlobals::atomnum + 2 as ::core::ffi::c_int) as isize) =
                            *(*CGlobals::Gxyz.offset(k as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                        *(*A.offset(k as isize))
                            .offset((CGlobals::atomnum + 3 as ::core::ffi::c_int) as isize) =
                            *(*CGlobals::Gxyz.offset(k as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                        *(*A.offset(k as isize))
                            .offset((CGlobals::atomnum + 4 as ::core::ffi::c_int) as isize) =
                            *(*CGlobals::Gxyz.offset(k as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                    }
                    k += 1;
                }
            }
            *B.offset(CGlobals::atomnum as isize) = 0.0f64;
            *B.offset((CGlobals::atomnum + 1 as ::core::ffi::c_int) as isize) =
                CGlobals::Ref_DipMx / AU2Debye;
            *B.offset((CGlobals::atomnum + 2 as ::core::ffi::c_int) as isize) =
                CGlobals::Ref_DipMy / AU2Debye;
            *B.offset((CGlobals::atomnum + 3 as ::core::ffi::c_int) as isize) =
                CGlobals::Ref_DipMz / AU2Debye;
            i = 0 as ::core::ffi::c_int;
            'port_c_scope_13101: {
                k = 1 as ::core::ffi::c_int;
                while k <= CGlobals::atomnum + 4 as ::core::ffi::c_int {
                    'port_c_scope_13225: {
                        'port_c_scope_13226: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= CGlobals::atomnum + 4 as ::core::ffi::c_int {
                                'port_c_scope_13230: {
                                    *A2.offset(i as isize) =
                                        *(*A.offset(j as isize)).offset(k as isize);
                                    i += 1;
                                }
                                j += 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            N = (CGlobals::atomnum + 4 as ::core::ffi::c_int) as INTEGER;
            NRHS = 1 as ::core::ffi::c_int as INTEGER;
            LDA = N;
            LDB = N;
            IPIV = malloc((::core::mem::size_of::<INTEGER>() as size_t).wrapping_mul(N as size_t))
                as *mut INTEGER;
            dgesv_(
                &raw mut N,
                &raw mut NRHS,
                A2,
                &raw mut LDA,
                IPIV,
                B,
                &raw mut LDB,
                &raw mut INFO,
            );
            if INFO == 0 as ::core::ffi::c_int {
                'port_c_scope_13145: {
                    printf(b"Success\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            } else {
                'port_c_scope_13146: {
                    printf(
                        b"Failure: linear dependent\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_13110: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum {
                    'port_c_scope_13114: {
                        printf(
                            b"  Atom=%4d  Fitting Effective Charge=%15.11f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i + 1 as ::core::ffi::c_int,
                            *B.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    dpx = 0.0f64;
    dpy = 0.0f64;
    dpz = 0.0f64;
    'port_c_scope_12412: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_12986: {
                x = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                y = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                z = *(*CGlobals::Gxyz.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
                dpx += AU2Debye * *B.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) * x;
                dpy += AU2Debye * *B.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) * y;
                dpz += AU2Debye * *B.offset((ct_AN - 1 as ::core::ffi::c_int) as isize) * z;
            }
            ct_AN += 1;
        }
    }
    tdp = sqrt(dpx * dpx + dpy * dpy + dpz * dpz);
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"  Magnitude of dipole moment %15.10f (Debye)\n\0" as *const u8
            as *const ::core::ffi::c_char,
        tdp,
    );
    printf(
        b"  Component x y z  %15.10f %15.10f %15.10f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        dpx,
        dpy,
        dpz,
    );
    total_diff = 0.0f64;
    'port_c_scope_12418: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < CGlobals::Ngrid1 {
            'port_c_scope_12511: {
                'port_c_scope_12512: {
                    n2 = 0 as ::core::ffi::c_int;
                    while n2 < CGlobals::Ngrid2 {
                        'port_c_scope_12516: {
                            'port_c_scope_12517: {
                                n3 = 0 as ::core::ffi::c_int;
                                while n3 < CGlobals::Ngrid3 {
                                    'port_c_scope_12521: {
                                        if *(*(*CGlobals::grid_flag.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize)
                                            == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12524: {
                                                x = *(*(*CGlobals::X_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                                y = *(*(*CGlobals::Y_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                                z = *(*(*CGlobals::Z_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                                'port_c_scope_12528: {
                                                    Rn1 = -MaxRn1;
                                                    while Rn1 <= MaxRn1 {
                                                        'port_c_scope_12532: {
                                                            'port_c_scope_12533: {
                                                                Rn2 = -MaxRn2;
                                                                while Rn2 <= MaxRn2 {
                                                                    'port_c_scope_12537: {
                                                                        'port_c_scope_12538: {
                                                                            Rn3 = -MaxRn3;
                                                                            while Rn3 <= MaxRn3 {
                                                                                'port_c_scope_12542: {
                                                                                    cx = Rn1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + Rn2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize]
                                                                                        + Rn3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][1 as ::core::ffi::c_int as usize];
                                                                                    cy = Rn1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + Rn2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize]
                                                                                        + Rn3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][2 as ::core::ffi::c_int as usize];
                                                                                    cz = Rn1 as ::core::ffi::c_double
                                                                                        * CGlobals::tv[1 as ::core::ffi::c_int
                                                                                            as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + Rn2 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[2 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize]
                                                                                        + Rn3 as ::core::ffi::c_double
                                                                                            * CGlobals::tv[3 as ::core::ffi::c_int
                                                                                                as usize][3 as ::core::ffi::c_int as usize];
                                                                                    'port_c_scope_12546: {
                                                                                        j = 1 as ::core::ffi::c_int;
                                                                                        while j <= CGlobals::atomnum {
                                                                                            'port_c_scope_12550: {
                                                                                                dx = x
                                                                                                    - (*(*CGlobals::Gxyz.offset(j as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) + cx);
                                                                                                dy = y
                                                                                                    - (*(*CGlobals::Gxyz.offset(j as isize))
                                                                                                        .offset(2 as ::core::ffi::c_int as isize) + cy);
                                                                                                dz = z
                                                                                                    - (*(*CGlobals::Gxyz.offset(j as isize))
                                                                                                        .offset(3 as ::core::ffi::c_int as isize) + cz);
                                                                                                rij = sqrt(dx * dx + dy * dy + dz * dz);
                                                                                                dif = -*(*(*CGlobals::VHart.offset(n1 as isize)).offset(n2 as isize))
                                                                                                    .offset(n3 as isize)
                                                                                                    + *B.offset((j - 1 as ::core::ffi::c_int) as isize) / rij;
                                                                                                total_diff += dif * dif;
                                                                                            }
                                                                                            j += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                Rn3 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    Rn2 += 1;
                                                                }
                                                            }
                                                        }
                                                        Rn1 += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    n3 += 1;
                                }
                            }
                        }
                        n2 += 1;
                    }
                }
            }
            n1 += 1;
        }
    }
    total_diff = sqrt(total_diff) / (GridVol * num_grid as ::core::ffi::c_double);
    printf(
        b"RMS between the given ESP and fitting charges (Hartree/Bohr^3)=%15.12f\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
        total_diff,
    );
    'port_c_scope_12421: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum + 10 as ::core::ffi::c_int {
            'port_c_scope_12458: {
                free(*A.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(A as *mut ::core::ffi::c_void);
    free(B as *mut ::core::ffi::c_void);
    free(A2 as *mut ::core::ffi::c_void);
    free(IPIV as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn find_grids() {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut n1: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut n3: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut wsp: ::core::ffi::c_int = 0;
    static mut wan: ::core::ffi::c_int = 0;
    static mut x: ::core::ffi::c_double = 0.;
    static mut y: ::core::ffi::c_double = 0.;
    static mut z: ::core::ffi::c_double = 0.;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut r: ::core::ffi::c_double = 0.;
    static mut nn1: ::core::ffi::c_int = 0;
    'port_c_scope_11797: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < CGlobals::Ngrid1 {
            'port_c_scope_12326: {
                'port_c_scope_12327: {
                    n2 = 0 as ::core::ffi::c_int;
                    while n2 < CGlobals::Ngrid2 {
                        'port_c_scope_12331: {
                            'port_c_scope_12332: {
                                n3 = 0 as ::core::ffi::c_int;
                                while n3 < CGlobals::Ngrid3 {
                                    'port_c_scope_12336: {
                                        *(*(*CGlobals::grid_flag.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize) = 0 as ::core::ffi::c_int;
                                    }
                                    n3 += 1;
                                }
                            }
                        }
                        n2 += 1;
                    }
                }
            }
            n1 += 1;
        }
    }
    'port_c_scope_11798: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < CGlobals::Ngrid1 {
            'port_c_scope_12064: {
                'port_c_scope_12065: {
                    n2 = 0 as ::core::ffi::c_int;
                    while n2 < CGlobals::Ngrid2 {
                        'port_c_scope_12069: {
                            'port_c_scope_12070: {
                                n3 = 0 as ::core::ffi::c_int;
                                while n3 < CGlobals::Ngrid3 {
                                    'port_c_scope_12074: {
                                        x = *(*(*CGlobals::X_grid.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize);
                                        y = *(*(*CGlobals::Y_grid.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize);
                                        z = *(*(*CGlobals::Z_grid.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize);
                                        po = 0 as ::core::ffi::c_int;
                                        ct_AN = 1 as ::core::ffi::c_int;
                                        loop {
                                            'port_c_scope_12102: {
                                                wan = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                                                dx = x - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize);
                                                dy = y - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize);
                                                dz = z - *(*CGlobals::Gxyz.offset(ct_AN as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize);
                                                r = sqrt(dx * dx + dy * dy + dz * dz);
                                                if CGlobals::Atom_vdw[wan as usize] == 0.0f64 {
                                                    'port_c_scope_12142: {
                                                        printf(
                                                            b"unknown van der Waal radius of atom %d\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            wan,
                                                        );
                                                        printf(
                                                            b"Please set your value for van der Waal radius of atom %d\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            wan,
                                                        );
                                                        exit(1 as ::core::ffi::c_int);
                                                    }
                                                }
                                                if r < CGlobals::scale2
                                                    * CGlobals::Atom_vdw[wan as usize]
                                                {
                                                    po = 1 as ::core::ffi::c_int;
                                                }
                                                ct_AN += 1;
                                            }
                                            if !(ct_AN <= CGlobals::atomnum
                                                && po == 0 as ::core::ffi::c_int)
                                            {
                                                break;
                                            }
                                        }
                                        if po == 1 as ::core::ffi::c_int {
                                            *(*(*CGlobals::grid_flag.offset(n1 as isize))
                                                .offset(n2 as isize))
                                            .offset(n3 as isize) = 1 as ::core::ffi::c_int;
                                        }
                                    }
                                    n3 += 1;
                                }
                            }
                        }
                        n2 += 1;
                    }
                }
            }
            n1 += 1;
        }
    }
    'port_c_scope_11799: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < CGlobals::Ngrid1 {
            'port_c_scope_11803: {
                'port_c_scope_11804: {
                    n2 = 0 as ::core::ffi::c_int;
                    while n2 < CGlobals::Ngrid2 {
                        'port_c_scope_11808: {
                            'port_c_scope_11809: {
                                n3 = 0 as ::core::ffi::c_int;
                                while n3 < CGlobals::Ngrid3 {
                                    'port_c_scope_11813: {
                                        if *(*(*CGlobals::grid_flag.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize)
                                            == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_11816: {
                                                x = *(*(*CGlobals::X_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                                y = *(*(*CGlobals::Y_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                                z = *(*(*CGlobals::Z_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                                po = 1 as ::core::ffi::c_int;
                                                ct_AN = 1 as ::core::ffi::c_int;
                                                loop {
                                                    'port_c_scope_11848: {
                                                        wan = *CGlobals::WhatSpecies
                                                            .offset(ct_AN as isize);
                                                        dx = x - *(*CGlobals::Gxyz
                                                            .offset(ct_AN as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                        dy = y - *(*CGlobals::Gxyz
                                                            .offset(ct_AN as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                        dz = z - *(*CGlobals::Gxyz
                                                            .offset(ct_AN as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                        r = sqrt(dx * dx + dy * dy + dz * dz);
                                                        if r < CGlobals::scale1
                                                            * CGlobals::Atom_vdw[wan as usize]
                                                        {
                                                            po = 0 as ::core::ffi::c_int;
                                                        }
                                                        ct_AN += 1;
                                                    }
                                                    if !(ct_AN <= CGlobals::atomnum
                                                        && po == 1 as ::core::ffi::c_int)
                                                    {
                                                        break;
                                                    }
                                                }
                                                if po == 0 as ::core::ffi::c_int {
                                                    *(*(*CGlobals::grid_flag
                                                        .offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                    .offset(n3 as isize) = 0 as ::core::ffi::c_int;
                                                }
                                            }
                                        }
                                    }
                                    n3 += 1;
                                }
                            }
                        }
                        n2 += 1;
                    }
                }
            }
            n1 += 1;
        }
    };
}
pub unsafe extern "C" fn read_vhart(mut file: *mut ::core::ffi::c_char) {
    static mut i: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut n1: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut n3: ::core::ffi::c_int = 0;
    static mut tmp0: ::core::ffi::c_double = 0.;
    static mut fp: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
    static mut ctmp1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    fp = fopen(file, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_9397: {
            fscanf(
                fp,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp1 as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp1 as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::atomnum,
            );
            CGlobals::Gxyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_9416: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_10490: {
                        let fresh0 = &raw mut *CGlobals::Gxyz.offset(ct_AN as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            fscanf(
                fp,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ngrid1,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ngrid2,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ngrid3,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid1 as ::core::ffi::c_double
                    * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
            CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid1 as ::core::ffi::c_double
                    * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
            CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid1 as ::core::ffi::c_double
                    * CGlobals::gtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
            CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid2 as ::core::ffi::c_double
                    * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
            CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid2 as ::core::ffi::c_double
                    * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
            CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid2 as ::core::ffi::c_double
                    * CGlobals::gtv[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
            CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid3 as ::core::ffi::c_double
                    * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize];
            CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid3 as ::core::ffi::c_double
                    * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize];
            CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                CGlobals::Ngrid3 as ::core::ffi::c_double
                    * CGlobals::gtv[3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
            CGlobals::VHart = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Ngrid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_9432: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_10101: {
                        let fresh1 = &raw mut *CGlobals::VHart.offset(n1 as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Ngrid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_10103: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_10107: {
                                    let fresh2 = &raw mut *(*CGlobals::VHart.offset(n1 as isize))
                                        .offset(n2 as isize);
                                    *fresh2 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(CGlobals::Ngrid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            CGlobals::X_grid = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Ngrid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_9434: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_10029: {
                        let fresh3 = &raw mut *CGlobals::X_grid.offset(n1 as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Ngrid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_10031: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_10035: {
                                    let fresh4 = &raw mut *(*CGlobals::X_grid.offset(n1 as isize))
                                        .offset(n2 as isize);
                                    *fresh4 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(CGlobals::Ngrid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            CGlobals::Y_grid = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Ngrid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_9436: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_9957: {
                        let fresh5 = &raw mut *CGlobals::Y_grid.offset(n1 as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Ngrid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9959: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_9963: {
                                    let fresh6 = &raw mut *(*CGlobals::Y_grid.offset(n1 as isize))
                                        .offset(n2 as isize);
                                    *fresh6 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(CGlobals::Ngrid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            CGlobals::Z_grid = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Ngrid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_9438: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_9885: {
                        let fresh7 = &raw mut *CGlobals::Z_grid.offset(n1 as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Ngrid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9887: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_9891: {
                                    let fresh8 = &raw mut *(*CGlobals::Z_grid.offset(n1 as isize))
                                        .offset(n2 as isize);
                                    *fresh8 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(CGlobals::Ngrid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            CGlobals::grid_flag = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Ngrid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_int;
            'port_c_scope_9440: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_9809: {
                        let fresh9 = &raw mut *CGlobals::grid_flag.offset(n1 as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                .wrapping_mul(CGlobals::Ngrid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_int;
                        'port_c_scope_9811: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_9815: {
                                    let fresh10 = &raw mut *(*CGlobals::grid_flag
                                        .offset(n1 as isize))
                                    .offset(n2 as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                            .wrapping_mul(CGlobals::Ngrid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_int;
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            'port_c_scope_9441: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_9748: {
                        fscanf(
                            fp,
                            b"%d %lf %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::WhatSpecies.offset(ct_AN as isize) as *mut ::core::ffi::c_int,
                            &raw mut tmp0,
                            (*CGlobals::Gxyz.offset(ct_AN as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(ct_AN as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(ct_AN as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    ct_AN += 1;
                }
            }
            'port_c_scope_9442: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_9686: {
                        'port_c_scope_9687: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_9691: {
                                    'port_c_scope_9692: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < CGlobals::Ngrid3 {
                                            'port_c_scope_9696: {
                                                fscanf(
                                                    fp,
                                                    b"%lf\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*(*CGlobals::VHart.offset(n1 as isize))
                                                        .offset(n2 as isize))
                                                    .offset(n3 as isize)
                                                        as *mut ::core::ffi::c_double,
                                                );
                                            }
                                            n3 += 1;
                                        }
                                    }
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            'port_c_scope_9443: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_9455: {
                        'port_c_scope_9456: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_9460: {
                                    'port_c_scope_9461: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < CGlobals::Ngrid3 {
                                            'port_c_scope_9465: {
                                                *(*(*CGlobals::X_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize) = n1 as ::core::ffi::c_double
                                                    * CGlobals::gtv
                                                        [1 as ::core::ffi::c_int as usize]
                                                        [1 as ::core::ffi::c_int as usize]
                                                    + n2 as ::core::ffi::c_double
                                                        * CGlobals::gtv
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                    + n3 as ::core::ffi::c_double
                                                        * CGlobals::gtv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize]
                                                    + CGlobals::Grid_Origin
                                                        [1 as ::core::ffi::c_int as usize];
                                                *(*(*CGlobals::Y_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize) = n1 as ::core::ffi::c_double
                                                    * CGlobals::gtv
                                                        [1 as ::core::ffi::c_int as usize]
                                                        [2 as ::core::ffi::c_int as usize]
                                                    + n2 as ::core::ffi::c_double
                                                        * CGlobals::gtv
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                    + n3 as ::core::ffi::c_double
                                                        * CGlobals::gtv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize]
                                                    + CGlobals::Grid_Origin
                                                        [2 as ::core::ffi::c_int as usize];
                                                *(*(*CGlobals::Z_grid.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize) = n1 as ::core::ffi::c_double
                                                    * CGlobals::gtv
                                                        [1 as ::core::ffi::c_int as usize]
                                                        [3 as ::core::ffi::c_int as usize]
                                                    + n2 as ::core::ffi::c_double
                                                        * CGlobals::gtv
                                                            [2 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize]
                                                    + n3 as ::core::ffi::c_double
                                                        * CGlobals::gtv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize]
                                                    + CGlobals::Grid_Origin
                                                        [3 as ::core::ffi::c_int as usize];
                                            }
                                            n3 += 1;
                                        }
                                    }
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_9398: {
            printf(
                b"Failure of reading vhart file.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn read_vna(mut file: *mut ::core::ffi::c_char) {
    static mut i: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut n1: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut n3: ::core::ffi::c_int = 0;
    static mut tmp0: ::core::ffi::c_double = 0.;
    static mut fp: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
    static mut ctmp1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    fp = fopen(file, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_10587: {
            fscanf(
                fp,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp1 as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp1 as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::atomnum,
            );
            fscanf(
                fp,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut CGlobals::Grid_Origin as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ngrid1,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ngrid2,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp,
                b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ngrid3,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut CGlobals::gtv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            CGlobals::VNA = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Ngrid1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_10609: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_10743: {
                        let fresh11 = &raw mut *CGlobals::VNA.offset(n1 as isize);
                        *fresh11 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Ngrid2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_10745: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_10749: {
                                    let fresh12 = &raw mut *(*CGlobals::VNA.offset(n1 as isize))
                                        .offset(n2 as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(CGlobals::Ngrid3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            'port_c_scope_10610: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_10686: {
                        fscanf(
                            fp,
                            b"%d %lf %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::WhatSpecies.offset(ct_AN as isize) as *mut ::core::ffi::c_int,
                            &raw mut tmp0,
                            (*CGlobals::Gxyz.offset(ct_AN as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(ct_AN as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(ct_AN as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    ct_AN += 1;
                }
            }
            'port_c_scope_10611: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < CGlobals::Ngrid1 {
                    'port_c_scope_10622: {
                        'port_c_scope_10623: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < CGlobals::Ngrid2 {
                                'port_c_scope_10627: {
                                    'port_c_scope_10628: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < CGlobals::Ngrid3 {
                                            'port_c_scope_10632: {
                                                fscanf(
                                                    fp,
                                                    b"%lf\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*(*CGlobals::VNA.offset(n1 as isize))
                                                        .offset(n2 as isize))
                                                    .offset(n3 as isize)
                                                        as *mut ::core::ffi::c_double,
                                                );
                                            }
                                            n3 += 1;
                                        }
                                    }
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_10588: {
            printf(b"Failure of reading vna file.\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn read_input(mut file: *mut ::core::ffi::c_char) {
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut spe: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut coordinates_unit: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut r_vec2: [::core::ffi::c_double; 20] = [0.; 20];
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut Species: [::core::ffi::c_char; 20] = [0; 20];
    let mut buf: [::core::ffi::c_char; MAXBUF as usize] = [0; MAXBUF as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if input_open(file) != 0 {
        'port_c_scope_9289: {
            fp = input_find(b"Dipole\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_9304: {
                    fscanf(
                        fp,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                    );
                    fscanf(
                        fp,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                    );
                    fscanf(
                        fp,
                        b"%s %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::Ref_DipMx,
                        &raw mut CGlobals::Ref_DipMy,
                        &raw mut CGlobals::Ref_DipMz,
                    );
                }
            }
            input_close();
        }
    } else {
        'port_c_scope_9290: {
            exit(0 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn Species2int(mut Species: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    static mut i: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    while i < CGlobals::SpeciesNum && po == 0 as ::core::ffi::c_int {
        'port_c_scope_15437: {
            if SEQ(
                Species,
                *CGlobals::SpeName.offset(i as isize) as *mut ::core::ffi::c_char,
            ) == 1 as ::core::ffi::c_int
            {
                'port_c_scope_15448: {
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if po == 0 as ::core::ffi::c_int {
                i += 1;
            }
        }
    }
    if po == 1 as ::core::ffi::c_int {
        return i;
    } else {
        'port_c_scope_15403: {
            printf(
                b"%s is an invalid species name in Atoms.SpeciesAndCoordinates\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Species,
            );
            printf(b"Please check your input file\n\0" as *const u8 as *const ::core::ffi::c_char);
            MPI_Finalize();
            exit(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn SEQ(
    mut str1: *mut ::core::ffi::c_char,
    mut str2: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    l1 = strlen(str1 as *const ::core::ffi::c_char) as ::core::ffi::c_int;
    l2 = strlen(str2 as *const ::core::ffi::c_char) as ::core::ffi::c_int;
    result = 1 as ::core::ffi::c_int;
    if l1 == l2 {
        'port_c_scope_15483: {
            'port_c_scope_15488: {
                i = 0 as ::core::ffi::c_int;
                while i <= l1 - 1 as ::core::ffi::c_int {
                    'port_c_scope_15492: {
                        if *str1.offset(i as isize) as ::core::ffi::c_int
                            != *str2.offset(i as isize) as ::core::ffi::c_int
                        {
                            result = 0 as ::core::ffi::c_int;
                        }
                    }
                    i += 1;
                }
            }
        }
    } else {
        result = 0 as ::core::ffi::c_int;
    }
    return result;
}
pub unsafe extern "C" fn set_vdw() {
    CGlobals::Atom_vdw[1 as ::core::ffi::c_int as usize] = 1.20f64 / BohrR;
    CGlobals::Atom_vdw[2 as ::core::ffi::c_int as usize] = 1.40f64 / BohrR;
    CGlobals::Atom_vdw[3 as ::core::ffi::c_int as usize] = 1.82f64 / BohrR;
    CGlobals::Atom_vdw[4 as ::core::ffi::c_int as usize] = 1.53f64 / BohrR;
    CGlobals::Atom_vdw[5 as ::core::ffi::c_int as usize] = 1.92f64 / BohrR;
    CGlobals::Atom_vdw[6 as ::core::ffi::c_int as usize] = 1.70f64 / BohrR;
    CGlobals::Atom_vdw[7 as ::core::ffi::c_int as usize] = 1.55f64 / BohrR;
    CGlobals::Atom_vdw[8 as ::core::ffi::c_int as usize] = 1.52f64 / BohrR;
    CGlobals::Atom_vdw[9 as ::core::ffi::c_int as usize] = 1.47f64 / BohrR;
    CGlobals::Atom_vdw[10 as ::core::ffi::c_int as usize] = 1.54f64 / BohrR;
    CGlobals::Atom_vdw[11 as ::core::ffi::c_int as usize] = 2.27f64 / BohrR;
    CGlobals::Atom_vdw[12 as ::core::ffi::c_int as usize] = 1.73f64 / BohrR;
    CGlobals::Atom_vdw[13 as ::core::ffi::c_int as usize] = 1.84f64 / BohrR;
    CGlobals::Atom_vdw[14 as ::core::ffi::c_int as usize] = 2.10f64 / BohrR;
    CGlobals::Atom_vdw[15 as ::core::ffi::c_int as usize] = 1.80f64 / BohrR;
    CGlobals::Atom_vdw[16 as ::core::ffi::c_int as usize] = 1.80f64 / BohrR;
    CGlobals::Atom_vdw[17 as ::core::ffi::c_int as usize] = 1.75f64 / BohrR;
    CGlobals::Atom_vdw[18 as ::core::ffi::c_int as usize] = 1.88f64 / BohrR;
    CGlobals::Atom_vdw[19 as ::core::ffi::c_int as usize] = 2.75f64 / BohrR;
    CGlobals::Atom_vdw[20 as ::core::ffi::c_int as usize] = 2.31f64 / BohrR;
    CGlobals::Atom_vdw[21 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[22 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[23 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[24 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[25 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[26 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[27 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[28 as ::core::ffi::c_int as usize] = 1.63f64 / BohrR;
    CGlobals::Atom_vdw[29 as ::core::ffi::c_int as usize] = 1.40f64 / BohrR;
    CGlobals::Atom_vdw[30 as ::core::ffi::c_int as usize] = 1.31f64 / BohrR;
    CGlobals::Atom_vdw[31 as ::core::ffi::c_int as usize] = 1.87f64 / BohrR;
    CGlobals::Atom_vdw[32 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[33 as ::core::ffi::c_int as usize] = 1.85f64 / BohrR;
    CGlobals::Atom_vdw[34 as ::core::ffi::c_int as usize] = 1.90f64 / BohrR;
    CGlobals::Atom_vdw[35 as ::core::ffi::c_int as usize] = 1.85f64 / BohrR;
    CGlobals::Atom_vdw[36 as ::core::ffi::c_int as usize] = 2.02f64 / BohrR;
    CGlobals::Atom_vdw[37 as ::core::ffi::c_int as usize] = 2.75f64 / BohrR;
    CGlobals::Atom_vdw[38 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[39 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[40 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[41 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[42 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[43 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[44 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[45 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[46 as ::core::ffi::c_int as usize] = 1.63f64 / BohrR;
    CGlobals::Atom_vdw[47 as ::core::ffi::c_int as usize] = 1.72f64 / BohrR;
    CGlobals::Atom_vdw[48 as ::core::ffi::c_int as usize] = 1.58f64 / BohrR;
    CGlobals::Atom_vdw[49 as ::core::ffi::c_int as usize] = 1.93f64 / BohrR;
    CGlobals::Atom_vdw[50 as ::core::ffi::c_int as usize] = 2.17f64 / BohrR;
    CGlobals::Atom_vdw[51 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[52 as ::core::ffi::c_int as usize] = 2.06f64 / BohrR;
    CGlobals::Atom_vdw[53 as ::core::ffi::c_int as usize] = 1.98f64 / BohrR;
    CGlobals::Atom_vdw[54 as ::core::ffi::c_int as usize] = 2.16f64 / BohrR;
    CGlobals::Atom_vdw[55 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[56 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[57 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[58 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[59 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[60 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[61 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[62 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[63 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[64 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[65 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[66 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[67 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[68 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[69 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[70 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[71 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[72 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[73 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[74 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[75 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[76 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[77 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[78 as ::core::ffi::c_int as usize] = 1.75f64 / BohrR;
    CGlobals::Atom_vdw[79 as ::core::ffi::c_int as usize] = 1.66f64 / BohrR;
    CGlobals::Atom_vdw[80 as ::core::ffi::c_int as usize] = 1.55f64 / BohrR;
    CGlobals::Atom_vdw[81 as ::core::ffi::c_int as usize] = 1.96f64 / BohrR;
    CGlobals::Atom_vdw[82 as ::core::ffi::c_int as usize] = 2.02f64 / BohrR;
    CGlobals::Atom_vdw[83 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[84 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[85 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[86 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[87 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[88 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[89 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[90 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[91 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[92 as ::core::ffi::c_int as usize] = 1.86f64 / BohrR;
    CGlobals::Atom_vdw[93 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[94 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[95 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[96 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[97 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[98 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[99 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[100 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[101 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[102 as ::core::ffi::c_int as usize] = 0.00f64;
    CGlobals::Atom_vdw[103 as ::core::ffi::c_int as usize] = 0.00f64;
}
pub unsafe extern "C" fn Cross_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
    mut c: *mut ::core::ffi::c_double,
) {
    *c.offset(1 as ::core::ffi::c_int as isize) = *a.offset(2 as ::core::ffi::c_int as isize)
        * *b.offset(3 as ::core::ffi::c_int as isize)
        - *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize);
    *c.offset(2 as ::core::ffi::c_int as isize) = *a.offset(3 as ::core::ffi::c_int as isize)
        * *b.offset(1 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    *c.offset(3 as ::core::ffi::c_int as isize) = *a.offset(1 as ::core::ffi::c_int as isize)
        * *b.offset(2 as ::core::ffi::c_int as isize)
        - *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize);
}
pub unsafe extern "C" fn Dot_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut sum: ::core::ffi::c_double = 0.;
    sum = *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize)
        + *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize)
        + *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    return sum;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    pub static mut SpeciesNum: ::core::ffi::c_int = 0;
    pub static mut atomnum: ::core::ffi::c_int = 0;
    pub static mut Ngrid3: ::core::ffi::c_int = 0;
    pub static mut Ngrid2: ::core::ffi::c_int = 0;
    pub static mut Ngrid1: ::core::ffi::c_int = 0;
    pub static mut Modified_MK: ::core::ffi::c_int = 0;
    pub static mut l_i: ::core::ffi::c_int = 0;
    pub static mut s_i: ::core::ffi::c_int = 0;
    pub static mut po_s: ::core::ffi::c_int = 0;
    pub static mut c_i: ::core::ffi::c_int = 0;
    pub static mut po_l: ::core::ffi::c_int = 0;
    pub static mut po_c: ::core::ffi::c_int = 0;
    pub static mut Grid_Origin: [::core::ffi::c_double; 4] = [0.; 4];
    pub static mut gtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut Atom_vdw: [::core::ffi::c_double; 105] = [0.; 105];
    pub static mut Ref_DipMy: ::core::ffi::c_double = 0.;
    pub static mut Ref_DipMx: ::core::ffi::c_double = 0.;
    pub static mut Ref_DipMz: ::core::ffi::c_double = 0.;
    pub static mut scale1: ::core::ffi::c_double = 0.;
    pub static mut scale2: ::core::ffi::c_double = 0.;
    pub static mut WhatSpecies: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Gxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut SpeName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut SpeBasis: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut SpeVPS: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut VHart: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut VNA: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut X_grid: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Y_grid: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Z_grid: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut grid_flag: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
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

pub const YOUSO10: ::core::ffi::c_int = 500;

pub const MAXBUF: ::core::ffi::c_int = 1024;

pub const fp_bsize: ::core::ffi::c_int = 1048576;

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
