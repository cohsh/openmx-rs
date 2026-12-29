// Original source: source/gen_defile.c.
// /**********************************************************************
//   gen_defile.c
//
//       Compile:
//          gcc gen_defile.c -lm -o gen_defile
//
//       Usage:
//          ./gen_defile input1.out input2.out output.de
//
//       Definition of difference:
//          input2 - input1 = output
//
//   Log of gen_defile.c:
//
//      16/Aug/2016  Released by T. Ozaki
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn rewind(__stream: *mut FILE);
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn toupper(__c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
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
pub const MAXNEST: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const MAXBUF: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut atomnum1: ::core::ffi::c_int = 0;
    let mut atomnum2: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 40] = [0; 40];
    let mut i_vec2: [::core::ffi::c_int; 40] = [0; 40];
    let mut unitvector_unit: ::core::ffi::c_int = 0;
    let mut Gxyz1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Gxyz2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut s_vec: [*mut ::core::ffi::c_char; 40] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 40];
    let mut AtomChar: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut ctmp: [::core::ffi::c_char; 100] = [0; 100];
    let mut buf: [::core::ffi::c_char; MAXBUF as usize] = [0; MAXBUF as usize];
    let mut buf2: [::core::ffi::c_char; MAXBUF as usize] = [0; MAXBUF as usize];
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp3: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if argc != 4 as ::core::ffi::c_int {
        'port_c_scope_6783: {
            printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  ./gen_defile input1.out input2.out output.de\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    if input_open(*argv.offset(1 as ::core::ffi::c_int as isize)) == 0 as ::core::ffi::c_int {
        'port_c_scope_6755: {
            printf(
                b"Could not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_int(
        b"Atoms.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut atomnum1,
        0 as ::core::ffi::c_int,
    );
    Gxyz1 = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((atomnum1 + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_5818: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum1 + 1 as ::core::ffi::c_int {
            'port_c_scope_6705: {
                let fresh0 = &raw mut *Gxyz1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(30 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    AtomChar = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul((atomnum1 + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_5820: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum1 + 1 as ::core::ffi::c_int {
            'port_c_scope_6660: {
                let fresh1 = &raw mut *AtomChar.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(100 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    CGlobals::fp = input_find(b"<coordinates.forces\0" as *const u8 as *const ::core::ffi::c_char);
    if !CGlobals::fp.is_null() {
        'port_c_scope_6558: {
            fscanf(
                CGlobals::fp,
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut tmp1,
            );
            'port_c_scope_6560: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_6581: {
                        fscanf(
                            CGlobals::fp,
                            b"%lf %s %lf %lf %lf %lf %lf %lf\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut tmp0,
                            *AtomChar.offset(i as isize),
                            (*Gxyz1.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*Gxyz1.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*Gxyz1.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            &raw mut tmp1,
                            &raw mut tmp2,
                            &raw mut tmp3,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(b"coordinates.forces>\0" as *const u8 as *const ::core::ffi::c_char) == 0
            {
                'port_c_scope_6563: {
                    printf(
                        b"Format error for coordinates.forces\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"Atoms.UnitVectors.Unit\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut unitvector_unit,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    CGlobals::fp = input_find(b"<Atoms.Unitvectors\0" as *const u8 as *const ::core::ffi::c_char);
    if !CGlobals::fp.is_null() {
        'port_c_scope_6355: {
            'port_c_scope_6356: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_6462: {
                        fscanf(
                            CGlobals::fp,
                            b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(b"Atoms.Unitvectors>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_6442: {
                    printf(
                        b"Format error for Atoms.Unitvectors\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            if unitvector_unit == 1 as ::core::ffi::c_int {
                'port_c_scope_6360: {
                    'port_c_scope_6361: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_6365: {
                                tv[i as usize][1 as ::core::ffi::c_int as usize] =
                                    tv[i as usize][1 as ::core::ffi::c_int as usize] * BohrR;
                                tv[i as usize][2 as ::core::ffi::c_int as usize] =
                                    tv[i as usize][2 as ::core::ffi::c_int as usize] * BohrR;
                                tv[i as usize][3 as ::core::ffi::c_int as usize] =
                                    tv[i as usize][3 as ::core::ffi::c_int as usize] * BohrR;
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    CGlobals::fp = input_find(
        b"Decomposed.energies.(Hartree).with.respect.to.atom\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    if !CGlobals::fp.is_null() {
        'port_c_scope_6279: {
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                MAXBUF,
                CGlobals::fp,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                MAXBUF,
                CGlobals::fp,
            );
            'port_c_scope_6282: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_6286: {
                        fgets(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            MAXBUF,
                            CGlobals::fp,
                        );
                        sscanf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            b"%d %s %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            &raw mut ctmp as *mut ::core::ffi::c_char,
                            &raw mut tmp1,
                        );
                        *(*Gxyz1.offset(i as isize)).offset(4 as ::core::ffi::c_int as isize) =
                            -tmp1;
                    }
                    i += 1;
                }
            }
        }
    }
    input_close();
    if input_open(*argv.offset(2 as ::core::ffi::c_int as isize)) == 0 as ::core::ffi::c_int {
        'port_c_scope_6247: {
            printf(
                b"Could not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(2 as ::core::ffi::c_int as isize),
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_int(
        b"Atoms.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut atomnum2,
        0 as ::core::ffi::c_int,
    );
    if atomnum1 != atomnum2 {
        'port_c_scope_6219: {
            printf(
                b"The number of atoms is different from each other.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::fp = input_find(
        b"Decomposed.energies.(Hartree).with.respect.to.atom\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    if !CGlobals::fp.is_null() {
        'port_c_scope_6135: {
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                MAXBUF,
                CGlobals::fp,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                MAXBUF,
                CGlobals::fp,
            );
            'port_c_scope_6138: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_6142: {
                        fgets(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            MAXBUF,
                            CGlobals::fp,
                        );
                        sscanf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            b"%d %s %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            &raw mut ctmp as *mut ::core::ffi::c_char,
                            &raw mut tmp1,
                        );
                        *(*Gxyz1.offset(i as isize)).offset(4 as ::core::ffi::c_int as isize) +=
                            tmp1;
                    }
                    i += 1;
                }
            }
        }
    }
    input_close();
    fp1 = fopen(
        *argv.offset(3 as ::core::ffi::c_int as isize),
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast::<FILE>() {
        'port_c_scope_5911: {
            fprintf(
                fp1,
                b"%14.7f %14.7f %14.7f\n\0" as *const u8 as *const ::core::ffi::c_char,
                tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b"%14.7f %14.7f %14.7f\n\0" as *const u8 as *const ::core::ffi::c_char,
                tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b"%14.7f %14.7f %14.7f\n\0" as *const u8 as *const ::core::ffi::c_char,
                tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b"%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                atomnum1,
            );
            'port_c_scope_5929: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_5940: {
                        fprintf(
                            fp1,
                            b"%4d %3s %10.5f %10.5f %10.5f %10.5f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *AtomChar.offset(i as isize),
                            *(*Gxyz1.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*Gxyz1.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                            *(*Gxyz1.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize),
                            *(*Gxyz1.offset(i as isize)).offset(4 as ::core::ffi::c_int as isize)
                                * 27.2113845f64,
                        );
                    }
                    i += 1;
                }
            }
            fclose(fp1);
        }
    } else {
        'port_c_scope_5912: {
            printf(
                b"error in saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(3 as ::core::ffi::c_int as isize),
            );
        }
    }
    'port_c_scope_5836: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum1 + 1 as ::core::ffi::c_int {
            'port_c_scope_5887: {
                free(*Gxyz1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Gxyz1 as *mut ::core::ffi::c_void);
    'port_c_scope_5838: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum1 + 1 as ::core::ffi::c_int {
            'port_c_scope_5851: {
                free(*AtomChar.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(AtomChar as *mut ::core::ffi::c_void);
    return 0;
}
pub unsafe extern "C" fn input_open(mut fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    CGlobals::nestlevel += 1;
    if CGlobals::nestlevel >= MAXNEST {
        'port_c_scope_3528: {
            printf(
                b"input_open: can not open a further file. nestlevel=%d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::nestlevel,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    CGlobals::fpnest[CGlobals::nestlevel as usize] =
        fopen(fname, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    CGlobals::fp = CGlobals::fpnest[CGlobals::nestlevel as usize];
    CGlobals::errorlevel = 0 as ::core::ffi::c_int;
    if CGlobals::fp == NULL.cast::<FILE>() {
        'port_c_scope_3487: {
            printf(
                b"input_open: can not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    return 1 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn input_close() -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    ret = fclose(CGlobals::fp);
    CGlobals::fp = NULL.cast::<FILE>();
    CGlobals::nestlevel -= 1;
    if CGlobals::nestlevel >= 0 as ::core::ffi::c_int {
        CGlobals::fp = CGlobals::fpnest[CGlobals::nestlevel as usize];
    }
    return ret;
}
unsafe extern "C" fn strlen_trim(mut str: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    len = strlen(str) as ::core::ffi::c_int;
    'port_c_scope_3739: {
        i = len - 1 as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            'port_c_scope_3745: {
                if *str.offset(i as isize) as ::core::ffi::c_int != ' ' as i32
                    || *str.offset(i as isize) as ::core::ffi::c_int != '\t' as i32
                {
                    return i + 1 as ::core::ffi::c_int;
                }
            }
            i += 1;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn string_toupper(mut buf: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut c: *mut ::core::ffi::c_char = buf;
    while *c != 0 {
        'port_c_scope_5042: {
            *c = toupper(*c as ::core::ffi::c_int) as ::core::ffi::c_char;
            c = c.offset(1);
        }
    }
    return buf;
}
pub unsafe extern "C" fn mystrcasestr(
    mut str1: *mut ::core::ffi::c_char,
    mut str2: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut s1: [::core::ffi::c_char; 500] = [0; 500];
    let mut s2: [::core::ffi::c_char; 500] = [0; 500];
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    strcpy(&raw mut s1 as *mut ::core::ffi::c_char, str1);
    strcpy(&raw mut s2 as *mut ::core::ffi::c_char, str2);
    string_toupper(&raw mut s1 as *mut ::core::ffi::c_char);
    string_toupper(&raw mut s2 as *mut ::core::ffi::c_char);
    c = strstr(
        &raw mut s1 as *mut ::core::ffi::c_char,
        &raw mut s2 as *mut ::core::ffi::c_char,
    );
    if c == NULL.cast::<::core::ffi::c_char>() {
        'port_c_scope_4991: {
            return NULL.cast::<::core::ffi::c_char>();
        }
    } else {
        'port_c_scope_4992: {
            return str1.offset(c.offset_from(&raw mut s1 as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as isize) as *mut ::core::ffi::c_char;
        }
    };
}
unsafe extern "C" fn nexttoken(mut c: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    while *c as ::core::ffi::c_int == ' ' as i32 || *c as ::core::ffi::c_int == '\t' as i32 {
        c = c.offset(1);
    }
    return c;
}
pub unsafe extern "C" fn input_cmpstring(
    mut str: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    mut nvals: ::core::ffi::c_int,
    mut strval: *mut *mut ::core::ffi::c_char,
    mut ivals: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut lenstr: ::core::ffi::c_int = 0;
    let mut lenstrval: ::core::ffi::c_int = 0;
    lenstr = strlen_trim(str);
    'port_c_scope_3599: {
        i = 0 as ::core::ffi::c_int;
        while i < nvals {
            'port_c_scope_3605: {
                lenstrval = strlen_trim(*strval.offset(i as isize));
                if CGlobals::printlevel > 10 as ::core::ffi::c_int {
                    'port_c_scope_3697: {
                        printf(
                            b"%d %d %s %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            lenstr,
                            lenstrval,
                            str,
                            *strval.offset(i as isize),
                        );
                    }
                }
                if lenstr == lenstrval
                    && strncasecmp(str, *strval.offset(i as isize), lenstr as size_t)
                        == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_3610: {
                        if CGlobals::printlevel > 10 as ::core::ffi::c_int {
                            'port_c_scope_3654: {
                                printf(
                                    b"<%s> found\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    *strval.offset(i as isize),
                                );
                            }
                        }
                        *ret = *ivals.offset(i as isize);
                        if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                            'port_c_scope_3617: {
                                printf(
                                    b"%s=%s %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    str,
                                    *strval.offset(i as isize),
                                    *ivals.offset(i as isize),
                                );
                            }
                        }
                        return 1 as ::core::ffi::c_int;
                    }
                }
            }
            i += 1;
        }
    }
    return 0 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn input_errorCount() -> ::core::ffi::c_int {
    return CGlobals::errorlevel;
}
pub const SIZE_LOGICAL_DEFAULT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const BUFSIZE: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
pub unsafe extern "C" fn input_logical(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    defval: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut strval: [*mut ::core::ffi::c_char; SIZE_LOGICAL_DEFAULT as usize] = [
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"yes\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"true\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b".true.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ok\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"no\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"false\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b".false.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ng\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut ival: [::core::ffi::c_int; SIZE_LOGICAL_DEFAULT as usize] = [
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ];
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = defval;
    rewind(CGlobals::fp);
    'port_atomic_input_logical_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 10048703153582371463;
            break 'port_atomic_input_logical_0;
        }
        'port_c_scope_3843: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_logical_0;
            }
            'port_c_scope_3848: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_3949: {
                        current_block = 13337715977339493461;
                        break 'port_atomic_input_logical_0;
                    }
                }
                if !(input_cmpstring(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    ret,
                    SIZE_LOGICAL_DEFAULT,
                    &raw mut strval as *mut *mut ::core::ffi::c_char,
                    &raw mut ival as *mut ::core::ffi::c_int,
                ) != 0)
                {
                    'port_c_scope_3853: {
                        current_block = 13337715977339493461;
                        break 'port_atomic_input_logical_0;
                    }
                }
                'port_c_scope_3852: {
                    if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                        'port_c_scope_3859: {
                            printf(
                                b"%s=%s=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                key,
                                &raw mut val_inbuf as *mut ::core::ffi::c_char,
                                *ret,
                            );
                        }
                    }
                    return 1 as ::core::ffi::c_int;
                }
            }
        }
    }
    match current_block {
        10048703153582371463 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR, key=%s value=logical\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_int(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    defval: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = defval;
    rewind(CGlobals::fp);
    'port_atomic_input_int_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 12800627514080957624;
            break 'port_atomic_input_int_0;
        }
        'port_c_scope_4066: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_int_0;
            }
            'port_c_scope_4071: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_4117: {
                        current_block = 4743676756700877735;
                        break 'port_atomic_input_int_0;
                    }
                }
                nread = sscanf(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                    ret,
                );
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_4086: {
                        printf(
                            b"%s= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            *ret,
                        );
                    }
                }
                if nread != 1 as ::core::ffi::c_int {
                    'port_c_scope_4079: {
                        current_block = 4743676756700877735;
                        break 'port_atomic_input_int_0;
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        12800627514080957624 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR, key=%s value=int\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_double(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_double,
    defval: ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = defval;
    rewind(CGlobals::fp);
    'port_atomic_input_double_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 12800627514080957624;
            break 'port_atomic_input_double_0;
        }
        'port_c_scope_4228: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_double_0;
            }
            'port_c_scope_4233: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_4279: {
                        current_block = 14777774306775820860;
                        break 'port_atomic_input_double_0;
                    }
                }
                nread = sscanf(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    ret,
                );
                if nread != 1 as ::core::ffi::c_int {
                    'port_c_scope_4258: {
                        current_block = 14777774306775820860;
                        break 'port_atomic_input_double_0;
                    }
                }
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_4241: {
                        printf(
                            b"%s= %E\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            *ret,
                        );
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        12800627514080957624 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR, key=%s value=double\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return 0 as ::core::ffi::c_int;
        }
    };
}
pub unsafe extern "C" fn input_string(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_char,
    mut defval: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    strcpy(ret, defval);
    rewind(CGlobals::fp);
    'port_atomic_input_string_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 7651349459974463963;
            break 'port_atomic_input_string_0;
        }
        'port_c_scope_4391: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_string_0;
            }
            'port_c_scope_4396: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_4429: {
                        current_block = 648609835777859718;
                        break 'port_atomic_input_string_0;
                    }
                }
                strcpy(ret, &raw mut val_inbuf as *mut ::core::ffi::c_char);
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_4403: {
                        printf(
                            b"%s=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            ret,
                        );
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        7651349459974463963 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value=string\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_string2int(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    mut nvals: ::core::ffi::c_int,
    mut strval: *mut *mut ::core::ffi::c_char,
    mut ivals: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut iret: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = *ivals.offset(0 as ::core::ffi::c_int as isize);
    rewind(CGlobals::fp);
    'port_atomic_input_string2int_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 12800627514080957624;
            break 'port_atomic_input_string2int_0;
        }
        'port_c_scope_5652: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_string2int_0;
            }
            'port_c_scope_5657: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_5708: {
                        current_block = 8372807446601914324;
                        break 'port_atomic_input_string2int_0;
                    }
                }
                iret = input_cmpstring(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    ret,
                    nvals,
                    strval,
                    ivals,
                );
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_5673: {
                        printf(
                            b"%s=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            *ret,
                        );
                    }
                }
                if iret == 0 as ::core::ffi::c_int {
                    'port_c_scope_5667: {
                        current_block = 8372807446601914324;
                        break 'port_atomic_input_string2int_0;
                    }
                }
                return iret;
            }
        }
    }
    match current_block {
        12800627514080957624 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_stringv(
    mut key: *const ::core::ffi::c_char,
    nret: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_char,
    mut defval: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut i: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    'port_c_scope_4524: {
        i = 0 as ::core::ffi::c_int;
        while i < nret {
            'port_c_scope_4764: {
                strcpy(*ret.offset(i as isize), *defval.offset(i as isize));
            }
            i += 1;
        }
    }
    rewind(CGlobals::fp);
    's_35: loop {
        c = fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
        if c.is_null() {
            current_block = 11307063007268554308;
            break 's_35;
        }
        'port_c_scope_4548: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 's_35;
            }
            'port_c_scope_4553: {
                c = strstr(&raw mut buf as *mut ::core::ffi::c_char, key)
                    .offset(keylen as isize)
                    .offset(1 as ::core::ffi::c_int as isize);

                'port_c_scope_4555: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nret {
                        'port_c_scope_4607: {
                            c = nexttoken(c);
                            if sscanf(
                                c,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                *ret.offset(i as isize),
                            ) != 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_4628: {
                                    current_block = 13476890544028369076;
                                    break 's_35;
                                }
                            }
                            c = c.offset(strlen(*ret.offset(i as isize)) as isize);
                        }
                        i += 1;
                    }
                }

                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_4560: {
                        printf(b"%s= \0" as *const u8 as *const ::core::ffi::c_char, key);
                        'port_c_scope_4562: {
                            i = 0 as ::core::ffi::c_int;
                            while i < nret {
                                'port_c_scope_4572: {
                                    printf(
                                        b"%s|\0" as *const u8 as *const ::core::ffi::c_char,
                                        *ret.offset(i as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        11307063007268554308 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value= %d strings\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                key,
                nret,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_doublev(
    mut key: *const ::core::ffi::c_char,
    nret: ::core::ffi::c_int,
    mut ret: *mut ::core::ffi::c_double,
    mut defval: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut i: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    'port_c_scope_4811: {
        i = 0 as ::core::ffi::c_int;
        while i < nret {
            'port_c_scope_5146: {
                *ret.offset(i as isize) = *defval.offset(i as isize);
            }
            i += 1;
        }
    }
    rewind(CGlobals::fp);
    's_35: loop {
        c = fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
        if c.is_null() {
            current_block = 17478428563724192186;
            break 's_35;
        }
        'port_c_scope_4834: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 's_35;
            }
            'port_c_scope_4839: {
                c = mystrcasestr(&raw mut buf as *mut ::core::ffi::c_char, key);
                c = c.offset((keylen + 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_char;

                'port_c_scope_4842: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nret {
                        'port_c_scope_4894: {
                            c = nexttoken(c);
                            if sscanf(
                                c,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 2718042540321671894;
                                break 's_35;
                            }
                            if sscanf(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                ret.offset(i as isize) as *mut ::core::ffi::c_double,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 2718042540321671894;
                                break 's_35;
                            }
                            c = c.offset(strlen(&raw mut buf as *mut ::core::ffi::c_char) as isize);
                        }
                        i += 1;
                    }
                }

                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_4847: {
                        printf(b"%s= \0" as *const u8 as *const ::core::ffi::c_char, key);
                        'port_c_scope_4849: {
                            i = 0 as ::core::ffi::c_int;
                            while i < nret {
                                'port_c_scope_4859: {
                                    printf(
                                        b"%lf|\0" as *const u8 as *const ::core::ffi::c_char,
                                        *ret.offset(i as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        17478428563724192186 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value= %d doubles\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                key,
                nret,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_intv(
    mut key: *const ::core::ffi::c_char,
    mut nret: ::core::ffi::c_int,
    mut ret: *mut ::core::ffi::c_int,
    mut defval: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut i: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    'port_c_scope_5189: {
        i = 0 as ::core::ffi::c_int;
        while i < nret {
            'port_c_scope_5409: {
                *ret.offset(i as isize) = *defval.offset(i as isize);
            }
            i += 1;
        }
    }
    rewind(CGlobals::fp);
    's_35: loop {
        c = fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
        if c.is_null() {
            current_block = 11194104282611034094;
            break 's_35;
        }
        'port_c_scope_5212: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 's_35;
            }
            'port_c_scope_5217: {
                c = mystrcasestr(&raw mut buf as *mut ::core::ffi::c_char, key)
                    .offset(keylen as isize)
                    .offset(1 as ::core::ffi::c_int as isize);

                'port_c_scope_5219: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nret {
                        'port_c_scope_5271: {
                            c = nexttoken(c);
                            if sscanf(
                                c,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 9910360527082539940;
                                break 's_35;
                            }
                            if sscanf(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                ret.offset(i as isize) as *mut ::core::ffi::c_int,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 9910360527082539940;
                                break 's_35;
                            }
                            c = c.offset(strlen(&raw mut buf as *mut ::core::ffi::c_char) as isize);
                        }
                        i += 1;
                    }
                }

                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_5224: {
                        printf(b"%s=\0" as *const u8 as *const ::core::ffi::c_char, key);
                        'port_c_scope_5226: {
                            i = 1 as ::core::ffi::c_int;
                            while i < nret {
                                'port_c_scope_5236: {
                                    printf(
                                        b"%d|\0" as *const u8 as *const ::core::ffi::c_char,
                                        *ret.offset(i as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        11194104282611034094 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value= %d intv\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
                nret,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_find(mut key: *const ::core::ffi::c_char) -> *mut FILE {
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    rewind(CGlobals::fp);
    while !fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
        'port_c_scope_5456: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int
            {
                'port_c_scope_5461: {
                    return CGlobals::fp;
                }
            }
        }
    }
    return NULL.cast::<FILE>();
}
pub unsafe extern "C" fn input_last(mut key: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
    fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
    sscanf(
        &raw mut buf as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key_inbuf as *mut ::core::ffi::c_char,
    );
    buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
    if keylen == buflen
        && strncasecmp(
            key,
            &raw mut key_inbuf as *mut ::core::ffi::c_char,
            keylen as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_5546: {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    pub(super) static mut fp: *mut FILE = super::NULL.cast::<FILE>();
    pub(super) static mut nestlevel: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    pub(super) static mut fpnest: [*mut FILE; super::MAXNEST as usize] =
        [::core::ptr::null::<FILE>() as *mut FILE; super::MAXNEST as usize];
    pub(super) static mut printlevel: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pub(super) static mut errorlevel: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
