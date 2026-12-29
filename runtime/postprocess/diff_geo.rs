// Original source: source/diff_geo.c.
// /**********************************************************************
//   diff_geo.c:
//
//      diff_geo.c is a routine to calculate a root mean square of deviation,
//      a mean deviation between two geometrical Cartesian coordinates,
//      and a mean deviation between bond lengths.
//
//      This code follows GNU-GPL.
//
//      usage:
//               ./diff_geo file1.xyz file2.xyz -d rmsd
//
//         option
//            -d rmsd      a root mean square of deviation
//            -d md        a mean deviation
//            -d mdbl 2.2  a mean deviation between bond lengths,
//                         2.2 (Ang) means a cutoff bond length which
//                         can be taken into account in the calculation
//
//   Log of diff_geo.c:
//
//      26/Feb/2004  Released by T.Ozaki
//
// ***********************************************************************/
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
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn atof(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    static mut i: ::core::ffi::c_int = 0;
    static mut po_d: ::core::ffi::c_int = 0;
    static mut d_i: ::core::ffi::c_int = 0;
    static mut anal_switch: ::core::ffi::c_int = 0;
    static mut file1: [::core::ffi::c_char; 100] = [0; 100];
    static mut file2: [::core::ffi::c_char; 100] = [0; 100];
    printf(
        b"\n******************************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"******************************************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b" diff_geo: analysis of structural deviation.\n\0" as *const u8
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
    if argc != 5 as ::core::ffi::c_int && argc != 6 as ::core::ffi::c_int {
        'port_c_scope_8867: {
            printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  ./diff_geo file1.xyz file2.xyz -d rmsd\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b"   option\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"    -d rmsd      a root mean square of deviation\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"    -d md        a mean deviation\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"    -d mdbl 2.2  a mean deviation between bond lengths\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"                 2.2 (Ang) means a cutoff bond length which\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"                 can be taken into account in the calculation\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    po_d = 0 as ::core::ffi::c_int;
    'port_c_scope_8446: {
        i = 1 as ::core::ffi::c_int;
        while i < argc {
            'port_c_scope_8827: {
                if strcmp(
                    *argv.offset(i as isize),
                    b"-d\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_8830: {
                        po_d = 1 as ::core::ffi::c_int;
                        d_i = i;
                    }
                }
            }
            i += 1;
        }
    }
    if strcmp(
        *argv.offset((d_i + 1 as ::core::ffi::c_int) as isize),
        b"rmsd\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_8529: {
            anal_switch = 1 as ::core::ffi::c_int;
            if argc != 5 as ::core::ffi::c_int {
                'port_c_scope_8748: {
                    printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"  ./diff_geo file1.xyz file2.xyz -d rmsd\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(b"   option\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"    -d rmsd      a root mean square of deviation\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    -d md        a mean deviation\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    -d mdbl      a mean deviation between bond lengths\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                 2.2 (Ang) means a cutoff bond length which\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                 can be taken into account in the calculation\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    } else if strcmp(
        *argv.offset((d_i + 1 as ::core::ffi::c_int) as isize),
        b"md\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_8532: {
            anal_switch = 2 as ::core::ffi::c_int;
            if argc != 5 as ::core::ffi::c_int {
                'port_c_scope_8669: {
                    printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"  ./diff_geo file1.xyz file2.xyz -d md\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(b"   option\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"    -d rmsd      a root mean square of deviation\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    -d md        a mean deviation\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    -d mdbl      a mean deviation between bond lengths\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                 2.2 (Ang) means a cutoff bond length which\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                 can be taken into account in the calculation\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    } else if strcmp(
        *argv.offset((d_i + 1 as ::core::ffi::c_int) as isize),
        b"mdbl\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_8535: {
            anal_switch = 3 as ::core::ffi::c_int;
            if argc != 6 as ::core::ffi::c_int {
                'port_c_scope_8585: {
                    printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"  ./diff_geo file1.xyz file2.xyz -d mdbl 2.2\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(b"   option\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"    -d rmsd      a root mean square of deviation\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    -d md        a mean deviation\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    -d mdbl      a mean deviation between bond lengths\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                 2.2 (Ang) means a cutoff bond length which\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                 can be taken into account in the calculation\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            CGlobals::BL0 = atof(*argv.offset((d_i + 2 as ::core::ffi::c_int) as isize));
            if CGlobals::BL0 < 0.0f64 {
                'port_c_scope_8553: {
                    printf(
                        b"Cutoff bond length is negative.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    } else {
        'port_c_scope_8536: {
            printf(
                b"  This option is not supported.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    sprintf(
        &raw mut file1 as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
    );
    sprintf(
        &raw mut file2 as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(2 as ::core::ffi::c_int as isize),
    );
    read_xyzfiles(
        &raw mut file1 as *mut ::core::ffi::c_char,
        &raw mut file2 as *mut ::core::ffi::c_char,
    );
    if anal_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_8453: {
            minimize_rmsd();
        }
    } else if anal_switch == 2 as ::core::ffi::c_int {
        'port_c_scope_8456: {
            minimize_md();
        }
    } else if anal_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_8459: {
            calc_md_BL();
        }
    } else if anal_switch == 4 as ::core::ffi::c_int {
        'port_c_scope_8462: {
            /* Retain the original main old-style zero-argument call. The missing definition arguments make this call undefined if reached. */
            ::core::mem::transmute::<
                unsafe extern "C" fn(
                    *mut *mut ::core::ffi::c_double,
                    *mut *mut ::core::ffi::c_double,
                ),
                unsafe extern "C" fn(),
            >(generate_vec)();
        }
    }
    return 0;
}
pub unsafe extern "C" fn minimize_rmsd() -> ::core::mem::MaybeUninit<::core::ffi::c_double> {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut num1: ::core::ffi::c_int = 0;
    static mut num2: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut num_trial: ::core::ffi::c_int = 0;
    static mut ix: ::core::ffi::c_int = 0;
    static mut iy: ::core::ffi::c_int = 0;
    static mut iz: ::core::ffi::c_int = 0;
    static mut iq1: ::core::ffi::c_int = 0;
    static mut iq2: ::core::ffi::c_int = 0;
    static mut iq3: ::core::ffi::c_int = 0;
    static mut sumx: ::core::ffi::c_double = 0.;
    static mut sumy: ::core::ffi::c_double = 0.;
    static mut sumz: ::core::ffi::c_double = 0.;
    static mut cx1: ::core::ffi::c_double = 0.;
    static mut cy1: ::core::ffi::c_double = 0.;
    static mut cz1: ::core::ffi::c_double = 0.;
    static mut cx2: ::core::ffi::c_double = 0.;
    static mut cy2: ::core::ffi::c_double = 0.;
    static mut cz2: ::core::ffi::c_double = 0.;
    static mut xyz2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut MaxX: ::core::ffi::c_double = 0.;
    static mut MaxY: ::core::ffi::c_double = 0.;
    static mut MaxZ: ::core::ffi::c_double = 0.;
    static mut MaxQ1: ::core::ffi::c_double = 0.;
    static mut MaxQ2: ::core::ffi::c_double = 0.;
    static mut MaxQ3: ::core::ffi::c_double = 0.;
    static mut MinX: ::core::ffi::c_double = 0.;
    static mut MinY: ::core::ffi::c_double = 0.;
    static mut MinZ: ::core::ffi::c_double = 0.;
    static mut MinQ1: ::core::ffi::c_double = 0.;
    static mut MinQ2: ::core::ffi::c_double = 0.;
    static mut MinQ3: ::core::ffi::c_double = 0.;
    static mut dX: ::core::ffi::c_double = 0.;
    static mut dY: ::core::ffi::c_double = 0.;
    static mut dZ: ::core::ffi::c_double = 0.;
    static mut dQ1: ::core::ffi::c_double = 0.;
    static mut dQ2: ::core::ffi::c_double = 0.;
    static mut dQ3: ::core::ffi::c_double = 0.;
    static mut Min_RMSD: ::core::ffi::c_double = 0.;
    static mut Last_Min_RMSD: ::core::ffi::c_double = 0.;
    static mut Sx: ::core::ffi::c_double = 0.;
    static mut Sy: ::core::ffi::c_double = 0.;
    static mut Sz: ::core::ffi::c_double = 0.;
    static mut Cx: ::core::ffi::c_double = 0.;
    static mut Cy: ::core::ffi::c_double = 0.;
    static mut Cz: ::core::ffi::c_double = 0.;
    static mut Q1: ::core::ffi::c_double = 0.;
    static mut Q2: ::core::ffi::c_double = 0.;
    static mut Q3: ::core::ffi::c_double = 0.;
    static mut x: ::core::ffi::c_double = 0.;
    static mut y: ::core::ffi::c_double = 0.;
    static mut z: ::core::ffi::c_double = 0.;
    static mut dum: ::core::ffi::c_double = 0.;
    static mut Fx: ::core::ffi::c_double = 0.;
    static mut Fy: ::core::ffi::c_double = 0.;
    static mut Fz: ::core::ffi::c_double = 0.;
    static mut FQ1: ::core::ffi::c_double = 0.;
    static mut FQ2: ::core::ffi::c_double = 0.;
    static mut FQ3: ::core::ffi::c_double = 0.;
    static mut Rot: [[::core::ffi::c_double; 5]; 5] = [[0.; 5]; 5];
    xyz2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum2 + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3893: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_6011: {
                let fresh3 = &raw mut *xyz2.offset(ct_AN as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            ct_AN += 1;
        }
    }
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_3897: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_5954: {
                sumx += *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                sumy += *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                sumz += *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
            }
            ct_AN += 1;
        }
    }
    cx1 = cx1 / CGlobals::atomnum1 as ::core::ffi::c_double;
    cy1 = cy1 / CGlobals::atomnum1 as ::core::ffi::c_double;
    cz1 = cz1 / CGlobals::atomnum1 as ::core::ffi::c_double;
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_3904: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_5870: {
                sumx += *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                sumy += *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                sumz += *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
            }
            ct_AN += 1;
        }
    }
    cx2 = cx2 / CGlobals::atomnum2 as ::core::ffi::c_double;
    cy2 = cy2 / CGlobals::atomnum2 as ::core::ffi::c_double;
    cz2 = cz2 / CGlobals::atomnum2 as ::core::ffi::c_double;
    'port_c_scope_3908: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_5795: {
                *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize) -= cx1;
                *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize) -= cy1;
                *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize) -= cz1;
            }
            ct_AN += 1;
        }
    }
    'port_c_scope_3909: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_5744: {
                *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize) -= cx2;
                *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize) -= cy2;
                *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize) -= cz2;
            }
            ct_AN += 1;
        }
    }
    po = 0 as ::core::ffi::c_int;
    num1 = 12 as ::core::ffi::c_int;
    num2 = 20 as ::core::ffi::c_int;
    num_trial = 1 as ::core::ffi::c_int;
    Last_Min_RMSD = 10000.0f64;
    Min_RMSD = 1.0e+10f64;
    loop {
        'port_c_scope_4699: {
            if num_trial == 1 as ::core::ffi::c_int {
                'port_c_scope_5547: {
                    MaxX = 0.05f64;
                    MinX = -0.05f64;
                    MaxY = 0.05f64;
                    MinY = -0.05f64;
                    MaxZ = 0.05f64;
                    MinZ = -0.05f64;
                    MaxQ1 = 0.2f64;
                    MinQ1 = 0.0f64;
                    MaxQ2 = 0.2f64;
                    MinQ2 = 0.0f64;
                    MaxQ3 = 0.2f64;
                    MinQ3 = 0.0f64;
                }
            } else {
                'port_c_scope_5548: {
                    MaxX = Fx + 2.0f64 * dX;
                    MinX = Fx - 2.0f64 * dX;
                    MaxY = Fy + 2.0f64 * dY;
                    MinY = Fy - 2.0f64 * dY;
                    MaxZ = Fz + 2.0f64 * dZ;
                    MinZ = Fz - 2.0f64 * dZ;
                    MaxQ1 = FQ1 + 2.0f64 * dQ1;
                    MinQ1 = FQ1 - 2.0f64 * dQ1;
                    MaxQ2 = FQ2 + 2.0f64 * dQ2;
                    MinQ2 = FQ2 - 2.0f64 * dQ2;
                    MaxQ3 = FQ3 + 2.0f64 * dQ3;
                    MinQ3 = FQ3 - 2.0f64 * dQ3;
                }
            }
            dX = (MaxX - MinX) / num1 as ::core::ffi::c_double;
            dY = (MaxY - MinY) / num1 as ::core::ffi::c_double;
            dZ = (MaxZ - MinZ) / num1 as ::core::ffi::c_double;
            dQ1 = (MaxQ1 - MinQ1) / num2 as ::core::ffi::c_double;
            dQ2 = (MaxQ2 - MinQ2) / num2 as ::core::ffi::c_double;
            dQ3 = (MaxQ3 - MinQ3) / num2 as ::core::ffi::c_double;
            'port_c_scope_4712: {
                ix = 0 as ::core::ffi::c_int;
                while ix < num1 {
                    'port_c_scope_4752: {
                        x = MinX + ix as ::core::ffi::c_double * dX;
                        'port_c_scope_4754: {
                            iy = 0 as ::core::ffi::c_int;
                            while iy < num1 {
                                'port_c_scope_4758: {
                                    y = MinY + iy as ::core::ffi::c_double * dY;
                                    'port_c_scope_4760: {
                                        iz = 0 as ::core::ffi::c_int;
                                        while iz < num1 {
                                            'port_c_scope_4764: {
                                                z = MinZ + iz as ::core::ffi::c_double * dZ;
                                                'port_c_scope_4766: {
                                                    iq1 = 0 as ::core::ffi::c_int;
                                                    while iq1 < num2 {
                                                        'port_c_scope_4770: {
                                                            Q1 = MinQ1
                                                                + iq1 as ::core::ffi::c_double
                                                                    * dQ1;
                                                            Sx = sin(Q1);
                                                            Cx = cos(Q1);
                                                            'port_c_scope_4774: {
                                                                iq2 = 0 as ::core::ffi::c_int;
                                                                while iq2 < num2 {
                                                                    'port_c_scope_4778: {
                                                                        Q2 = MinQ2 + iq2 as ::core::ffi::c_double * dQ2;
                                                                        Sy = sin(Q2);
                                                                        Cy = cos(Q2);
                                                                        'port_c_scope_4782: {
                                                                            iq3 = 0 as ::core::ffi::c_int;
                                                                            while iq3 < num2 {
                                                                                'port_c_scope_4786: {
                                                                                    Q3 = MinQ3 + iq3 as ::core::ffi::c_double * dQ3;
                                                                                    Sz = sin(Q3);
                                                                                    Cz = cos(Q3);
                                                                                    Rot[1 as ::core::ffi::c_int
                                                                                        as usize][1 as ::core::ffi::c_int as usize] = Cy * Cz;
                                                                                    Rot[1 as ::core::ffi::c_int
                                                                                        as usize][2 as ::core::ffi::c_int as usize] = Sx * Sy * Cz
                                                                                        - Cx * Sz;
                                                                                    Rot[1 as ::core::ffi::c_int
                                                                                        as usize][3 as ::core::ffi::c_int as usize] = Cx * Sy * Cz
                                                                                        + Sx * Sz;
                                                                                    Rot[2 as ::core::ffi::c_int
                                                                                        as usize][1 as ::core::ffi::c_int as usize] = Cy * Sz;
                                                                                    Rot[2 as ::core::ffi::c_int
                                                                                        as usize][2 as ::core::ffi::c_int as usize] = Sx * Sy * Sz
                                                                                        + Cx * Cz;
                                                                                    Rot[2 as ::core::ffi::c_int
                                                                                        as usize][3 as ::core::ffi::c_int as usize] = Cx * Sy * Sz
                                                                                        - Sx * Cz;
                                                                                    Rot[3 as ::core::ffi::c_int
                                                                                        as usize][1 as ::core::ffi::c_int as usize] = -Sy;
                                                                                    Rot[3 as ::core::ffi::c_int
                                                                                        as usize][2 as ::core::ffi::c_int as usize] = Sx * Cy;
                                                                                    Rot[3 as ::core::ffi::c_int
                                                                                        as usize][3 as ::core::ffi::c_int as usize] = Cx * Cy;
                                                                                    'port_c_scope_4799: {
                                                                                        ct_AN = 1 as ::core::ffi::c_int;
                                                                                        while ct_AN <= CGlobals::atomnum1 {
                                                                                            'port_c_scope_4898: {
                                                                                                *(*xyz2.offset(ct_AN as isize))
                                                                                                    .offset(1 as ::core::ffi::c_int as isize) = Rot[1
                                                                                                    as ::core::ffi::c_int
                                                                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                                                                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) - x)
                                                                                                    + Rot[1 as ::core::ffi::c_int
                                                                                                        as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize) - y)
                                                                                                    + Rot[1 as ::core::ffi::c_int
                                                                                                        as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize) - z);
                                                                                                *(*xyz2.offset(ct_AN as isize))
                                                                                                    .offset(2 as ::core::ffi::c_int as isize) = Rot[2
                                                                                                    as ::core::ffi::c_int
                                                                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                                                                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) - x)
                                                                                                    + Rot[2 as ::core::ffi::c_int
                                                                                                        as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize) - y)
                                                                                                    + Rot[2 as ::core::ffi::c_int
                                                                                                        as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize) - z);
                                                                                                *(*xyz2.offset(ct_AN as isize))
                                                                                                    .offset(3 as ::core::ffi::c_int as isize) = Rot[3
                                                                                                    as ::core::ffi::c_int
                                                                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                                                                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) - x)
                                                                                                    + Rot[3 as ::core::ffi::c_int
                                                                                                        as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize) - y)
                                                                                                    + Rot[3 as ::core::ffi::c_int
                                                                                                        as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize) - z);
                                                                                            }
                                                                                            ct_AN += 1;
                                                                                        }
                                                                                    }
                                                                                    dum = rmsd(
                                                                                        CGlobals::Gxyz1, xyz2,
                                                                                    );
                                                                                    if dum
                                                                                        < Min_RMSD
                                                                                    {
                                                                                        'port_c_scope_4803: {
                                                                                            Min_RMSD = dum;
                                                                                            Fx = x;
                                                                                            Fy = y;
                                                                                            Fz = z;
                                                                                            FQ1 =
                                                                                                Q1;
                                                                                            FQ2 =
                                                                                                Q2;
                                                                                            FQ3 =
                                                                                                Q3;
                                                                                            printf(
                                                                                                b" trial=%2d x,y,z=%6.3f %6.3f %6.3f Q1,Q2,Q3=%6.3f %6.3f %6.3f RMSD=%12.9f\n\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                num_trial,
                                                                                                x,
                                                                                                y,
                                                                                                z,
                                                                                                Q1 / PI * 180.0f64,
                                                                                                Q2 / PI * 180.0f64,
                                                                                                Q3 / PI * 180.0f64,
                                                                                                dum,
                                                                                            );
                                                                                        }
                                                                                    }
                                                                                }
                                                                                iq3 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    iq2 += 1;
                                                                }
                                                            }
                                                        }
                                                        iq1 += 1;
                                                    }
                                                }
                                            }
                                            iz += 1;
                                        }
                                    }
                                }
                                iy += 1;
                            }
                        }
                    }
                    ix += 1;
                }
            }
            if fabs(Last_Min_RMSD - Min_RMSD) < 1.0e-5f64 {
                po = 1 as ::core::ffi::c_int;
            }
            printf(
                b" RMSD (previous trial)=%15.12f RMSD (current trial)=%15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Last_Min_RMSD,
                Min_RMSD,
            );
            Last_Min_RMSD = Min_RMSD;
            num_trial += 1;
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b" Final RMSD (Ang/Sqrt(N))=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Min_RMSD,
    );
    printf(
        b" Translated x,y,z (Ang) of centroid = %6.3f %6.3f %6.3f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        Fx,
        Fy,
        Fz,
    );
    printf(
        b" Rotation Angles  Q1,Q2,Q3 (Deg)    = %6.3f %6.3f %6.3f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        FQ1 / PI * 180.0f64,
        FQ2 / PI * 180.0f64,
        FQ3 / PI * 180.0f64,
    );
    Sx = sin(FQ1);
    Cx = cos(FQ1);
    Sy = sin(FQ2);
    Cy = cos(FQ2);
    Sz = sin(FQ3);
    Cz = cos(FQ3);
    Rot[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = Cy * Cz;
    Rot[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        Sx * Sy * Cz - Cx * Sz;
    Rot[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        Cx * Sy * Cz + Sx * Sz;
    Rot[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = Cy * Sz;
    Rot[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        Sx * Sy * Sz + Cx * Cz;
    Rot[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        Cx * Sy * Sz - Sx * Cz;
    Rot[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = -Sy;
    Rot[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] = Sx * Cy;
    Rot[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] = Cx * Cy;
    'port_c_scope_3936: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_4197: {
                *(*xyz2.offset(ct_AN as isize)).offset(1 as ::core::ffi::c_int as isize) = Rot
                    [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        - Fx)
                    + Rot[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - Fy)
                    + Rot[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - Fz);
                *(*xyz2.offset(ct_AN as isize)).offset(2 as ::core::ffi::c_int as isize) = Rot
                    [2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        - Fx)
                    + Rot[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - Fy)
                    + Rot[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - Fz);
                *(*xyz2.offset(ct_AN as isize)).offset(3 as ::core::ffi::c_int as isize) = Rot
                    [3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        - Fx)
                    + Rot[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - Fy)
                    + Rot[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - Fz);
            }
            ct_AN += 1;
        }
    }
    printf(
        b" generate a vector file, dgeo_vec.xsf\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    generate_vec(CGlobals::Gxyz1, xyz2);
    'port_c_scope_3939: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_3952: {
                free(*xyz2.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(xyz2 as *mut ::core::ffi::c_void);
    // The original caller discards this non-void fallthrough result.
    ::core::mem::MaybeUninit::uninit()
}
pub unsafe extern "C" fn rmsd(
    mut xyz1: *mut *mut ::core::ffi::c_double,
    mut xyz2: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut r2: ::core::ffi::c_double = 0.;
    static mut result: ::core::ffi::c_double = 0.;
    static mut sum: ::core::ffi::c_double = 0.;
    sum = 0.0f64;
    'port_c_scope_3744: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_3766: {
                dx = *(*xyz1.offset(ct_AN as isize)).offset(1 as ::core::ffi::c_int as isize)
                    - *(*xyz2.offset(ct_AN as isize)).offset(1 as ::core::ffi::c_int as isize);
                dy = *(*xyz1.offset(ct_AN as isize)).offset(2 as ::core::ffi::c_int as isize)
                    - *(*xyz2.offset(ct_AN as isize)).offset(2 as ::core::ffi::c_int as isize);
                dz = *(*xyz1.offset(ct_AN as isize)).offset(3 as ::core::ffi::c_int as isize)
                    - *(*xyz2.offset(ct_AN as isize)).offset(3 as ::core::ffi::c_int as isize);
                r2 = dx * dx + dy * dy + dz * dz;
                sum += r2;
            }
            ct_AN += 1;
        }
    }
    result = sqrt(sum / CGlobals::atomnum1 as ::core::ffi::c_double);
    return result;
}
pub unsafe extern "C" fn read_xyzfiles(
    mut file1: *mut ::core::ffi::c_char,
    mut file2: *mut ::core::ffi::c_char,
) {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut tmp1: ::core::ffi::c_double = 0.;
    static mut tmp2: ::core::ffi::c_double = 0.;
    static mut tmp3: ::core::ffi::c_double = 0.;
    static mut stmp: [::core::ffi::c_char; 20] = [0; 20];
    static mut fp: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    fp = fopen(
        file1 as *const ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL as *mut FILE {
        'port_c_scope_3542: {
            #[cfg(xt3)]
            crate::gcube2oned::setvbuf(
                fp.cast(),
                fp_buf.as_mut_ptr(),
                crate::gcube2oned::_IOFBF,
                fp_bsize as size_t,
            );
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::atomnum1,
            );
            CGlobals::Gxyz1 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum1 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3559: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum1 {
                    'port_c_scope_3670: {
                        let fresh0 = &raw mut *CGlobals::Gxyz1.offset(ct_AN as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::Species = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((CGlobals::atomnum1 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_3561: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum1 {
                    'port_c_scope_3629: {
                        let fresh1 = &raw mut *CGlobals::Species.offset(ct_AN as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(15 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    ct_AN += 1;
                }
            }
            'port_c_scope_3562: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum1 {
                    'port_c_scope_3572: {
                        fscanf(
                            fp,
                            b"%s %lf %lf %lf %lf %lf %lf\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut stmp as *mut ::core::ffi::c_char,
                            (*CGlobals::Gxyz1.offset(ct_AN as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz1.offset(ct_AN as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz1.offset(ct_AN as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            &raw mut tmp1,
                            &raw mut tmp2,
                            &raw mut tmp3,
                        );
                    }
                    ct_AN += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_3543: {
            printf(
                b"Failure of reading %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                file1,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    fp = fopen(
        file2 as *const ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL as *mut FILE {
        'port_c_scope_3375: {
            #[cfg(xt3)]
            crate::gcube2oned::setvbuf(
                fp.cast(),
                fp_buf.as_mut_ptr(),
                crate::gcube2oned::_IOFBF,
                fp_bsize as size_t,
            );
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::atomnum2,
            );
            CGlobals::Gxyz2 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum2 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3393: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum2 {
                    'port_c_scope_3474: {
                        let fresh2 = &raw mut *CGlobals::Gxyz2.offset(ct_AN as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            'port_c_scope_3394: {
                ct_AN = 1 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum2 {
                    'port_c_scope_3406: {
                        fscanf(
                            fp,
                            b"%s %lf %lf %lf %lf %lf %lf\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *CGlobals::Species.offset(ct_AN as isize),
                            (*CGlobals::Gxyz2.offset(ct_AN as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz2.offset(ct_AN as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz2.offset(ct_AN as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            &raw mut tmp1,
                            &raw mut tmp2,
                            &raw mut tmp3,
                        );
                    }
                    ct_AN += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_3376: {
            printf(
                b"Failure of reading %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                file2,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::atomnum1 != CGlobals::atomnum2 {
        'port_c_scope_3353: {
            printf(
                b"different in the number of atoms\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(1 as ::core::ffi::c_int);
        }
    }
}
pub unsafe extern "C" fn minimize_md() -> ::core::mem::MaybeUninit<::core::ffi::c_double> {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut num1: ::core::ffi::c_int = 0;
    static mut num2: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut num_trial: ::core::ffi::c_int = 0;
    static mut ix: ::core::ffi::c_int = 0;
    static mut iy: ::core::ffi::c_int = 0;
    static mut iz: ::core::ffi::c_int = 0;
    static mut iq1: ::core::ffi::c_int = 0;
    static mut iq2: ::core::ffi::c_int = 0;
    static mut iq3: ::core::ffi::c_int = 0;
    static mut sumx: ::core::ffi::c_double = 0.;
    static mut sumy: ::core::ffi::c_double = 0.;
    static mut sumz: ::core::ffi::c_double = 0.;
    static mut cx1: ::core::ffi::c_double = 0.;
    static mut cy1: ::core::ffi::c_double = 0.;
    static mut cz1: ::core::ffi::c_double = 0.;
    static mut cx2: ::core::ffi::c_double = 0.;
    static mut cy2: ::core::ffi::c_double = 0.;
    static mut cz2: ::core::ffi::c_double = 0.;
    static mut xyz2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut MaxX: ::core::ffi::c_double = 0.;
    static mut MaxY: ::core::ffi::c_double = 0.;
    static mut MaxZ: ::core::ffi::c_double = 0.;
    static mut MaxQ1: ::core::ffi::c_double = 0.;
    static mut MaxQ2: ::core::ffi::c_double = 0.;
    static mut MaxQ3: ::core::ffi::c_double = 0.;
    static mut MinX: ::core::ffi::c_double = 0.;
    static mut MinY: ::core::ffi::c_double = 0.;
    static mut MinZ: ::core::ffi::c_double = 0.;
    static mut MinQ1: ::core::ffi::c_double = 0.;
    static mut MinQ2: ::core::ffi::c_double = 0.;
    static mut MinQ3: ::core::ffi::c_double = 0.;
    static mut dX: ::core::ffi::c_double = 0.;
    static mut dY: ::core::ffi::c_double = 0.;
    static mut dZ: ::core::ffi::c_double = 0.;
    static mut dQ1: ::core::ffi::c_double = 0.;
    static mut dQ2: ::core::ffi::c_double = 0.;
    static mut dQ3: ::core::ffi::c_double = 0.;
    static mut Min_MD: ::core::ffi::c_double = 0.;
    static mut Last_Min_MD: ::core::ffi::c_double = 0.;
    static mut Sx: ::core::ffi::c_double = 0.;
    static mut Sy: ::core::ffi::c_double = 0.;
    static mut Sz: ::core::ffi::c_double = 0.;
    static mut Cx: ::core::ffi::c_double = 0.;
    static mut Cy: ::core::ffi::c_double = 0.;
    static mut Cz: ::core::ffi::c_double = 0.;
    static mut Q1: ::core::ffi::c_double = 0.;
    static mut Q2: ::core::ffi::c_double = 0.;
    static mut Q3: ::core::ffi::c_double = 0.;
    static mut x: ::core::ffi::c_double = 0.;
    static mut y: ::core::ffi::c_double = 0.;
    static mut z: ::core::ffi::c_double = 0.;
    static mut dum: ::core::ffi::c_double = 0.;
    static mut Fx: ::core::ffi::c_double = 0.;
    static mut Fy: ::core::ffi::c_double = 0.;
    static mut Fz: ::core::ffi::c_double = 0.;
    static mut FQ1: ::core::ffi::c_double = 0.;
    static mut FQ2: ::core::ffi::c_double = 0.;
    static mut FQ3: ::core::ffi::c_double = 0.;
    static mut Rot: [[::core::ffi::c_double; 5]; 5] = [[0.; 5]; 5];
    xyz2 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::atomnum2 + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_6204: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_8104: {
                let fresh4 = &raw mut *xyz2.offset(ct_AN as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            ct_AN += 1;
        }
    }
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_6208: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_8047: {
                sumx += *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                sumy += *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                sumz += *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
            }
            ct_AN += 1;
        }
    }
    cx1 = cx1 / CGlobals::atomnum1 as ::core::ffi::c_double;
    cy1 = cy1 / CGlobals::atomnum1 as ::core::ffi::c_double;
    cz1 = cz1 / CGlobals::atomnum1 as ::core::ffi::c_double;
    sumx = 0.0f64;
    sumy = 0.0f64;
    sumz = 0.0f64;
    'port_c_scope_6215: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_7963: {
                sumx += *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                sumy += *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                sumz += *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
            }
            ct_AN += 1;
        }
    }
    cx2 = cx2 / CGlobals::atomnum2 as ::core::ffi::c_double;
    cy2 = cy2 / CGlobals::atomnum2 as ::core::ffi::c_double;
    cz2 = cz2 / CGlobals::atomnum2 as ::core::ffi::c_double;
    'port_c_scope_6219: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_7888: {
                *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize) -= cx1;
                *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize) -= cy1;
                *(*CGlobals::Gxyz1.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize) -= cz1;
            }
            ct_AN += 1;
        }
    }
    'port_c_scope_6220: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_7837: {
                *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize) -= cx2;
                *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize) -= cy2;
                *(*CGlobals::Gxyz2.offset(ct_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize) -= cz2;
            }
            ct_AN += 1;
        }
    }
    po = 0 as ::core::ffi::c_int;
    num1 = 12 as ::core::ffi::c_int;
    num2 = 20 as ::core::ffi::c_int;
    num_trial = 1 as ::core::ffi::c_int;
    Last_Min_MD = 10000.0f64;
    Min_MD = 1.0e+10f64;
    loop {
        'port_c_scope_6794: {
            if num_trial == 1 as ::core::ffi::c_int {
                'port_c_scope_7640: {
                    MaxX = 0.05f64;
                    MinX = -0.05f64;
                    MaxY = 0.05f64;
                    MinY = -0.05f64;
                    MaxZ = 0.05f64;
                    MinZ = -0.05f64;
                    MaxQ1 = 0.2f64;
                    MinQ1 = 0.0f64;
                    MaxQ2 = 0.2f64;
                    MinQ2 = 0.0f64;
                    MaxQ3 = 0.2f64;
                    MinQ3 = 0.0f64;
                }
            } else {
                'port_c_scope_7641: {
                    MaxX = Fx + 2.0f64 * dX;
                    MinX = Fx - 2.0f64 * dX;
                    MaxY = Fy + 2.0f64 * dY;
                    MinY = Fy - 2.0f64 * dY;
                    MaxZ = Fz + 2.0f64 * dZ;
                    MinZ = Fz - 2.0f64 * dZ;
                    MaxQ1 = FQ1 + 2.0f64 * dQ1;
                    MinQ1 = FQ1 - 2.0f64 * dQ1;
                    MaxQ2 = FQ2 + 2.0f64 * dQ2;
                    MinQ2 = FQ2 - 2.0f64 * dQ2;
                    MaxQ3 = FQ3 + 2.0f64 * dQ3;
                    MinQ3 = FQ3 - 2.0f64 * dQ3;
                }
            }
            dX = (MaxX - MinX) / num1 as ::core::ffi::c_double;
            dY = (MaxY - MinY) / num1 as ::core::ffi::c_double;
            dZ = (MaxZ - MinZ) / num1 as ::core::ffi::c_double;
            dQ1 = (MaxQ1 - MinQ1) / num2 as ::core::ffi::c_double;
            dQ2 = (MaxQ2 - MinQ2) / num2 as ::core::ffi::c_double;
            dQ3 = (MaxQ3 - MinQ3) / num2 as ::core::ffi::c_double;
            'port_c_scope_6807: {
                ix = 0 as ::core::ffi::c_int;
                while ix < num1 {
                    'port_c_scope_6846: {
                        x = MinX + ix as ::core::ffi::c_double * dX;
                        'port_c_scope_6848: {
                            iy = 0 as ::core::ffi::c_int;
                            while iy < num1 {
                                'port_c_scope_6852: {
                                    y = MinY + iy as ::core::ffi::c_double * dY;
                                    'port_c_scope_6854: {
                                        iz = 0 as ::core::ffi::c_int;
                                        while iz < num1 {
                                            'port_c_scope_6858: {
                                                z = MinZ + iz as ::core::ffi::c_double * dZ;
                                                'port_c_scope_6860: {
                                                    iq1 = 0 as ::core::ffi::c_int;
                                                    while iq1 < num2 {
                                                        'port_c_scope_6864: {
                                                            Q1 = MinQ1
                                                                + iq1 as ::core::ffi::c_double
                                                                    * dQ1;
                                                            Sx = sin(Q1);
                                                            Cx = cos(Q1);
                                                            'port_c_scope_6868: {
                                                                iq2 = 0 as ::core::ffi::c_int;
                                                                while iq2 < num2 {
                                                                    'port_c_scope_6872: {
                                                                        Q2 = MinQ2 + iq2 as ::core::ffi::c_double * dQ2;
                                                                        Sy = sin(Q2);
                                                                        Cy = cos(Q2);
                                                                        'port_c_scope_6876: {
                                                                            iq3 = 0 as ::core::ffi::c_int;
                                                                            while iq3 < num2 {
                                                                                'port_c_scope_6880: {
                                                                                    Q3 = MinQ3 + iq3 as ::core::ffi::c_double * dQ3;
                                                                                    Sz = sin(Q3);
                                                                                    Cz = cos(Q3);
                                                                                    Rot[1 as ::core::ffi::c_int
                                                                                        as usize][1 as ::core::ffi::c_int as usize] = Cy * Cz;
                                                                                    Rot[1 as ::core::ffi::c_int
                                                                                        as usize][2 as ::core::ffi::c_int as usize] = Sx * Sy * Cz
                                                                                        - Cx * Sz;
                                                                                    Rot[1 as ::core::ffi::c_int
                                                                                        as usize][3 as ::core::ffi::c_int as usize] = Cx * Sy * Cz
                                                                                        + Sx * Sz;
                                                                                    Rot[2 as ::core::ffi::c_int
                                                                                        as usize][1 as ::core::ffi::c_int as usize] = Cy * Sz;
                                                                                    Rot[2 as ::core::ffi::c_int
                                                                                        as usize][2 as ::core::ffi::c_int as usize] = Sx * Sy * Sz
                                                                                        + Cx * Cz;
                                                                                    Rot[2 as ::core::ffi::c_int
                                                                                        as usize][3 as ::core::ffi::c_int as usize] = Cx * Sy * Sz
                                                                                        - Sx * Cz;
                                                                                    Rot[3 as ::core::ffi::c_int
                                                                                        as usize][1 as ::core::ffi::c_int as usize] = -Sy;
                                                                                    Rot[3 as ::core::ffi::c_int
                                                                                        as usize][2 as ::core::ffi::c_int as usize] = Sx * Cy;
                                                                                    Rot[3 as ::core::ffi::c_int
                                                                                        as usize][3 as ::core::ffi::c_int as usize] = Cx * Cy;
                                                                                    'port_c_scope_6893: {
                                                                                        ct_AN = 1 as ::core::ffi::c_int;
                                                                                        while ct_AN <= CGlobals::atomnum1 {
                                                                                            'port_c_scope_6991: {
                                                                                                *(*xyz2.offset(ct_AN as isize))
                                                                                                    .offset(1 as ::core::ffi::c_int as isize) = Rot[1
                                                                                                    as ::core::ffi::c_int
                                                                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                                                                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) - x)
                                                                                                    + Rot[1 as ::core::ffi::c_int
                                                                                                        as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize) - y)
                                                                                                    + Rot[1 as ::core::ffi::c_int
                                                                                                        as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize) - z);
                                                                                                *(*xyz2.offset(ct_AN as isize))
                                                                                                    .offset(2 as ::core::ffi::c_int as isize) = Rot[2
                                                                                                    as ::core::ffi::c_int
                                                                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                                                                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) - x)
                                                                                                    + Rot[2 as ::core::ffi::c_int
                                                                                                        as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize) - y)
                                                                                                    + Rot[2 as ::core::ffi::c_int
                                                                                                        as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize) - z);
                                                                                                *(*xyz2.offset(ct_AN as isize))
                                                                                                    .offset(3 as ::core::ffi::c_int as isize) = Rot[3
                                                                                                    as ::core::ffi::c_int
                                                                                                    as usize][1 as ::core::ffi::c_int as usize]
                                                                                                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) - x)
                                                                                                    + Rot[3 as ::core::ffi::c_int
                                                                                                        as usize][2 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(2 as ::core::ffi::c_int as isize) - y)
                                                                                                    + Rot[3 as ::core::ffi::c_int
                                                                                                        as usize][3 as ::core::ffi::c_int as usize]
                                                                                                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                                                                                                            .offset(3 as ::core::ffi::c_int as isize) - z);
                                                                                            }
                                                                                            ct_AN += 1;
                                                                                        }
                                                                                    }
                                                                                    dum = md(
                                                                                        CGlobals::Gxyz1, xyz2,
                                                                                    );
                                                                                    if dum < Min_MD
                                                                                    {
                                                                                        'port_c_scope_6897: {
                                                                                            Min_MD = dum;
                                                                                            Fx = x;
                                                                                            Fy = y;
                                                                                            Fz = z;
                                                                                            FQ1 =
                                                                                                Q1;
                                                                                            FQ2 =
                                                                                                Q2;
                                                                                            FQ3 =
                                                                                                Q3;
                                                                                            printf(
                                                                                                b" trial=%2d x,y,z=%6.3f %6.3f %6.3f Q1,Q2,Q3=%6.3f %6.3f %6.3f MD=%12.9f\n\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                                num_trial,
                                                                                                x,
                                                                                                y,
                                                                                                z,
                                                                                                Q1 / PI * 180.0f64,
                                                                                                Q2 / PI * 180.0f64,
                                                                                                Q3 / PI * 180.0f64,
                                                                                                dum,
                                                                                            );
                                                                                        }
                                                                                    }
                                                                                }
                                                                                iq3 += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                    iq2 += 1;
                                                                }
                                                            }
                                                        }
                                                        iq1 += 1;
                                                    }
                                                }
                                            }
                                            iz += 1;
                                        }
                                    }
                                }
                                iy += 1;
                            }
                        }
                    }
                    ix += 1;
                }
            }
            if fabs(Last_Min_MD - Min_MD) < 1.0e-5f64 {
                po = 1 as ::core::ffi::c_int;
            }
            printf(
                b" MD (previous trial)=%15.12f MD (current trial)=%15.12f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Last_Min_MD,
                Min_MD,
            );
            Last_Min_MD = Min_MD;
            num_trial += 1;
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b" Final MD (Ang/N)=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        Min_MD,
    );
    printf(
        b" Translated x,y,z (Ang) of centroid = %6.3f %6.3f %6.3f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        Fx,
        Fy,
        Fz,
    );
    printf(
        b" Rotation Angles  Q1,Q2,Q3 (Deg)    = %6.3f %6.3f %6.3f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        FQ1 / PI * 180.0f64,
        FQ2 / PI * 180.0f64,
        FQ3 / PI * 180.0f64,
    );
    Sx = sin(FQ1);
    Cx = cos(FQ1);
    Sy = sin(FQ2);
    Cy = cos(FQ2);
    Sz = sin(FQ3);
    Cz = cos(FQ3);
    Rot[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = Cy * Cz;
    Rot[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        Sx * Sy * Cz - Cx * Sz;
    Rot[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        Cx * Sy * Cz + Sx * Sz;
    Rot[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = Cy * Sz;
    Rot[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        Sx * Sy * Sz + Cx * Cz;
    Rot[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        Cx * Sy * Sz - Sx * Cz;
    Rot[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] = -Sy;
    Rot[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] = Sx * Cy;
    Rot[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] = Cx * Cy;
    'port_c_scope_6247: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_6298: {
                *(*xyz2.offset(ct_AN as isize)).offset(1 as ::core::ffi::c_int as isize) = Rot
                    [1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        - Fx)
                    + Rot[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - Fy)
                    + Rot[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - Fz);
                *(*xyz2.offset(ct_AN as isize)).offset(2 as ::core::ffi::c_int as isize) = Rot
                    [2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        - Fx)
                    + Rot[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - Fy)
                    + Rot[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - Fz);
                *(*xyz2.offset(ct_AN as isize)).offset(3 as ::core::ffi::c_int as isize) = Rot
                    [3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                    * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        - Fx)
                    + Rot[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize)
                            - Fy)
                    + Rot[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                        * (*(*CGlobals::Gxyz2.offset(ct_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize)
                            - Fz);
            }
            ct_AN += 1;
        }
    }
    printf(
        b" generate a vector file, dgeo_vec.xsf\n\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    generate_vec(CGlobals::Gxyz1, xyz2);
    'port_c_scope_6250: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum2 {
            'port_c_scope_6262: {
                free(*xyz2.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(xyz2 as *mut ::core::ffi::c_void);
    // The original caller discards this non-void fallthrough result.
    ::core::mem::MaybeUninit::uninit()
}
pub unsafe extern "C" fn md(
    mut xyz1: *mut *mut ::core::ffi::c_double,
    mut xyz2: *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut r: ::core::ffi::c_double = 0.;
    static mut result: ::core::ffi::c_double = 0.;
    static mut sum: ::core::ffi::c_double = 0.;
    sum = 0.0f64;
    'port_c_scope_6058: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum1 {
            'port_c_scope_6076: {
                dx = *(*xyz1.offset(ct_AN as isize)).offset(1 as ::core::ffi::c_int as isize)
                    - *(*xyz2.offset(ct_AN as isize)).offset(1 as ::core::ffi::c_int as isize);
                dy = *(*xyz1.offset(ct_AN as isize)).offset(2 as ::core::ffi::c_int as isize)
                    - *(*xyz2.offset(ct_AN as isize)).offset(2 as ::core::ffi::c_int as isize);
                dz = *(*xyz1.offset(ct_AN as isize)).offset(3 as ::core::ffi::c_int as isize)
                    - *(*xyz2.offset(ct_AN as isize)).offset(3 as ::core::ffi::c_int as isize);
                r = sqrt(dx * dx + dy * dy + dz * dz);
                sum += r;
            }
            ct_AN += 1;
        }
    }
    result = sum / CGlobals::atomnum1 as ::core::ffi::c_double;
    return result;
}
pub unsafe extern "C" fn calc_md_BL() {
    static mut AN1: ::core::ffi::c_int = 0;
    static mut AN2: ::core::ffi::c_int = 0;
    static mut num: ::core::ffi::c_int = 0;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut r1: ::core::ffi::c_double = 0.;
    static mut r2: ::core::ffi::c_double = 0.;
    static mut dr: ::core::ffi::c_double = 0.;
    static mut sum: ::core::ffi::c_double = 0.;
    num = 0 as ::core::ffi::c_int;
    sum = 0.0f64;
    'port_c_scope_8149: {
        AN1 = 1 as ::core::ffi::c_int;
        while AN1 <= CGlobals::atomnum1 {
            'port_c_scope_8183: {
                'port_c_scope_8184: {
                    AN2 = 1 as ::core::ffi::c_int;
                    while AN2 <= CGlobals::atomnum2 {
                        'port_c_scope_8188: {
                            dx = *(*CGlobals::Gxyz1.offset(AN1 as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz1.offset(AN2 as isize))
                                    .offset(1 as ::core::ffi::c_int as isize);
                            dy = *(*CGlobals::Gxyz1.offset(AN1 as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz1.offset(AN2 as isize))
                                    .offset(2 as ::core::ffi::c_int as isize);
                            dz = *(*CGlobals::Gxyz1.offset(AN1 as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                - *(*CGlobals::Gxyz1.offset(AN2 as isize))
                                    .offset(3 as ::core::ffi::c_int as isize);
                            r1 = sqrt(dx * dx + dy * dy + dz * dz);
                            if r1 < CGlobals::BL0 {
                                'port_c_scope_8195: {
                                    num += 1;
                                    dx = *(*CGlobals::Gxyz2.offset(AN1 as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz2.offset(AN2 as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                    dy = *(*CGlobals::Gxyz2.offset(AN1 as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz2.offset(AN2 as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                    dz = *(*CGlobals::Gxyz2.offset(AN1 as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        - *(*CGlobals::Gxyz2.offset(AN2 as isize))
                                            .offset(3 as ::core::ffi::c_int as isize);
                                    r2 = sqrt(dx * dx + dy * dy + dz * dz);
                                    dr = r1 - r2;
                                    sum += sqrt(dr * dr);
                                }
                            }
                        }
                        AN2 += 1;
                    }
                }
            }
            AN1 += 1;
        }
    }
    sum = sum / num as ::core::ffi::c_double;
    printf(
        b" For bonds with a bond lenth below %5.2f(Ang)\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::BL0,
    );
    printf(
        b" MD_BL(Ang/bond) = %15.12f\n\n\0" as *const u8 as *const ::core::ffi::c_char,
        sum,
    );
}
pub unsafe extern "C" fn generate_vec(
    mut xyz1: *mut *mut ::core::ffi::c_double,
    mut xyz2: *mut *mut ::core::ffi::c_double,
) {
    static mut AN1: ::core::ffi::c_int = 0;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut xmin: ::core::ffi::c_double = 0.;
    static mut ymin: ::core::ffi::c_double = 0.;
    static mut zmin: ::core::ffi::c_double = 0.;
    static mut xmax: ::core::ffi::c_double = 0.;
    static mut ymax: ::core::ffi::c_double = 0.;
    static mut zmax: ::core::ffi::c_double = 0.;
    static mut fname: [::core::ffi::c_char; 100] = [0; 100];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"dgeo_vec.xsf\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL as *mut FILE {
        'port_c_scope_3997: {
            #[cfg(xt3)]
            crate::gcube2oned::setvbuf(
                fp.cast(),
                fp_buf.as_mut_ptr(),
                crate::gcube2oned::_IOFBF,
                fp_bsize as size_t,
            );
            fprintf(fp, b"ATOMS\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_4007: {
                AN1 = 1 as ::core::ffi::c_int;
                while AN1 <= CGlobals::atomnum1 {
                    'port_c_scope_4018: {
                        dx = *(*xyz2.offset(AN1 as isize)).offset(1 as ::core::ffi::c_int as isize)
                            - *(*xyz1.offset(AN1 as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                        dy = *(*xyz2.offset(AN1 as isize)).offset(2 as ::core::ffi::c_int as isize)
                            - *(*xyz1.offset(AN1 as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                        dz = *(*xyz2.offset(AN1 as isize)).offset(3 as ::core::ffi::c_int as isize)
                            - *(*xyz1.offset(AN1 as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                        fprintf(
                            fp,
                            b"%3s  %13.3E %13.3E %13.3E %13.3E %13.3E %13.3E\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *CGlobals::Species.offset(AN1 as isize),
                            *(*xyz1.offset(AN1 as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*xyz1.offset(AN1 as isize)).offset(2 as ::core::ffi::c_int as isize),
                            *(*xyz1.offset(AN1 as isize)).offset(3 as ::core::ffi::c_int as isize),
                            dx,
                            dy,
                            dz,
                        );
                    }
                    AN1 += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_3998: {
            printf(
                b"Failure of saving the xsf file.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    pub static mut atomnum2: ::core::ffi::c_int = 0;
    pub static mut atomnum1: ::core::ffi::c_int = 0;
    pub static mut Gxyz1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Gxyz2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut BL0: ::core::ffi::c_double = 0.;
    pub static mut Species: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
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

pub const fp_bsize: ::core::ffi::c_int = 1048576;
