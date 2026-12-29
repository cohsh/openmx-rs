// Original source: source/check_lead.c.

#![allow(clippy::missing_safety_doc, unused_must_use)]
extern "C" {
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_string2int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        nvals: ::core::ffi::c_int,
        strval: *mut *mut ::core::ffi::c_char,
        ivals: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_errorCount() -> ::core::ffi::c_int;
}
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type size_t = usize;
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
pub const YOUSO10: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
pub const asize10: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const print_std: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    static mut NL: ::core::ffi::c_int = 0;
    static mut NR: ::core::ffi::c_int = 0;
    Input_NEGF(argv);
    NL = Find_Size_LeftLeads();
    NR = Find_Size_RightLeads();
    Make_new_inputfile(argv, NL, NR);
    FreeArrays();
    return 0;
}
unsafe extern "C" fn Make_new_inputfile(
    mut argv: *mut *mut ::core::ffi::c_char,
    mut NL: ::core::ffi::c_int,
    mut NR: ::core::ffi::c_int,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut sp0: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sp1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sp2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sp3: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sp4: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut sp5: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fname2: [::core::ffi::c_char; asize10 as usize] = [0; asize10 as usize];
    let mut command0: [::core::ffi::c_char; (3 * asize10) as usize] = [0; (3 * asize10) as usize];
    static mut po: ::core::ffi::c_int = 0;
    static mut po1: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut num: ::core::ffi::c_int = 0;
    static mut cell: ::core::ffi::c_int = 0;
    static mut spe: ::core::ffi::c_int = 0;
    static mut x: ::core::ffi::c_double = 0.;
    static mut y: ::core::ffi::c_double = 0.;
    static mut z: ::core::ffi::c_double = 0.;
    sprintf(
        &raw mut fname2 as *mut ::core::ffi::c_char,
        b"%s_NEGF1\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
    );
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"The new input file, %s, was generated.\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname2 as *mut ::core::ffi::c_char,
    );
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    fp2 = fopen(
        &raw mut fname2 as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp2 != NULL.cast::<FILE>() {
        'port_c_scope_8020: {
            fp = fopen(
                *argv.offset(1 as ::core::ffi::c_int as isize),
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_8045: {
                    po = 0 as ::core::ffi::c_int;
                    loop {
                        'port_c_scope_8072: {
                            if fgets(&raw mut command0 as *mut ::core::ffi::c_char, asize10, fp)
                                != NULL.cast::<::core::ffi::c_char>()
                            {
                                'port_c_scope_8080: {
                                    command0[strlen(&raw mut command0 as *mut ::core::ffi::c_char)
                                        .wrapping_sub(1 as size_t)
                                        as usize] = '\0' as i32 as ::core::ffi::c_char;
                                    sp0 = strstr(
                                        &raw mut command0 as *mut ::core::ffi::c_char,
                                        b"LeftLeadAtoms.Number\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    sp1 = strstr(
                                        &raw mut command0 as *mut ::core::ffi::c_char,
                                        b"<LeftLeadAtoms.SpeciesAndCoordinates\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    sp2 = strstr(
                                        &raw mut command0 as *mut ::core::ffi::c_char,
                                        b"<LeftLeadAtoms.UnitVectors\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    sp3 = strstr(
                                        &raw mut command0 as *mut ::core::ffi::c_char,
                                        b"RightLeadAtoms.Number\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    sp4 = strstr(
                                        &raw mut command0 as *mut ::core::ffi::c_char,
                                        b"<RightLeadAtoms.SpeciesAndCoordinates\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    sp5 = strstr(
                                        &raw mut command0 as *mut ::core::ffi::c_char,
                                        b"<RightLeadAtoms.UnitVectors\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    if sp0 != NULL.cast::<::core::ffi::c_char>() {
                                        'port_c_scope_8095: {
                                            fprintf(
                                                fp2,
                                                b"LeftLeadAtoms.Number         %i\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                NL * CGlobals::Latomnum,
                                            );
                                        }
                                    } else if sp1 != NULL.cast::<::core::ffi::c_char>() {
                                        'port_c_scope_8098: {
                                            fprintf(
                                                fp2,
                                                b"%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut command0 as *mut ::core::ffi::c_char,
                                            );
                                            'port_c_scope_8847: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i <= CGlobals::Latomnum {
                                                    'port_c_scope_9069: {
                                                        fgets(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                            asize10,
                                                            fp,
                                                        );
                                                        command0[strlen(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        )
                                                        .wrapping_sub(1 as size_t)
                                                            as usize] =
                                                            '\0' as i32 as ::core::ffi::c_char;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            num = 0 as ::core::ffi::c_int;
                                            'port_c_scope_8849: {
                                                cell = 0 as ::core::ffi::c_int;
                                                while cell < NL {
                                                    'port_c_scope_8861: {
                                                        'port_c_scope_8862: {
                                                            i = 1 as ::core::ffi::c_int;
                                                            while i <= CGlobals::Latomnum {
                                                                'port_c_scope_8866: {
                                                                    spe = *CGlobals::L_WhatSpecies
                                                                        .offset(i as isize);
                                                                    x = *(*CGlobals::Lxyz
                                                                        .offset(i as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) + cell
                                                                        as ::core::ffi::c_double
                                                                        * CGlobals::Left_tv[3
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            [1 as ::core::ffi::c_int
                                                                                as usize];
                                                                    y = *(*CGlobals::Lxyz
                                                                        .offset(i as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) + cell
                                                                        as ::core::ffi::c_double
                                                                        * CGlobals::Left_tv[3
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            [2 as ::core::ffi::c_int
                                                                                as usize];
                                                                    z = *(*CGlobals::Lxyz
                                                                        .offset(i as isize))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) + cell
                                                                        as ::core::ffi::c_double
                                                                        * CGlobals::Left_tv[3
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            [3 as ::core::ffi::c_int
                                                                                as usize];
                                                                    num += 1;
                                                                    if CGlobals::coordinates_unit
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_8874: {
                                                                            fprintf(
                                                                                fp2,
                                                                                b" %4d %3s  %15.12f %15.12f %15.12f   %6.3f  %6.3f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                num,
                                                                                *CGlobals::SpeName.offset(spe as isize),
                                                                                x * BohrR,
                                                                                y * BohrR,
                                                                                z * BohrR,
                                                                                *(*CGlobals::Ldens.offset(i as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                                                *(*CGlobals::Ldens.offset(i as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                                            );
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_8875: {
                                                                            fprintf(
                                                                                fp2,
                                                                                b" %4d %3s  %15.12f %15.12f %15.12f   %6.3f  %6.3f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                num,
                                                                                *CGlobals::SpeName.offset(spe as isize),
                                                                                x,
                                                                                y,
                                                                                z,
                                                                                *(*CGlobals::Ldens.offset(i as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                                                *(*CGlobals::Ldens.offset(i as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    cell += 1;
                                                }
                                            }
                                            fprintf(
                                                fp2,
                                                b"LeftLeadAtoms.SpeciesAndCoordinates>\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    } else if sp2 != NULL.cast::<::core::ffi::c_char>() {
                                        'port_c_scope_8101: {
                                            fprintf(
                                                fp2,
                                                b"%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut command0 as *mut ::core::ffi::c_char,
                                            );
                                            'port_c_scope_8637: {
                                                i = 1 as ::core::ffi::c_int;
                                                while i <= 2 as ::core::ffi::c_int {
                                                    'port_c_scope_8787: {
                                                        fgets(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                            asize10,
                                                            fp,
                                                        );
                                                        command0[strlen(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        )
                                                        .wrapping_sub(1 as size_t)
                                                            as usize] =
                                                            '\0' as i32 as ::core::ffi::c_char;
                                                        fprintf(
                                                            fp2,
                                                            b"%s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            'port_c_scope_8638: {
                                                i = 1 as ::core::ffi::c_int;
                                                while i <= 2 as ::core::ffi::c_int {
                                                    'port_c_scope_8751: {
                                                        fgets(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                            asize10,
                                                            fp,
                                                        );
                                                        command0[strlen(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        )
                                                        .wrapping_sub(1 as size_t)
                                                            as usize] =
                                                            '\0' as i32 as ::core::ffi::c_char;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            if CGlobals::coordinates_unit == 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_8649: {
                                                    fprintf(
                                                        fp2,
                                                        b"  %15.12f %15.12f %15.12f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        NL as ::core::ffi::c_double
                                                            * CGlobals::Left_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                            * BohrR,
                                                        NL as ::core::ffi::c_double
                                                            * CGlobals::Left_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                            * BohrR,
                                                        NL as ::core::ffi::c_double
                                                            * CGlobals::Left_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                            * BohrR,
                                                    );
                                                }
                                            } else {
                                                'port_c_scope_8650: {
                                                    fprintf(
                                                        fp2,
                                                        b"  %15.12f %15.12f %15.12f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        NL as ::core::ffi::c_double
                                                            * CGlobals::Left_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize],
                                                        NL as ::core::ffi::c_double
                                                            * CGlobals::Left_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize],
                                                        NL as ::core::ffi::c_double
                                                            * CGlobals::Left_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize],
                                                    );
                                                }
                                            }
                                            fprintf(
                                                fp2,
                                                b"LeftLeadAtoms.UnitVectors>\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    } else if sp3 != NULL.cast::<::core::ffi::c_char>() {
                                        'port_c_scope_8104: {
                                            fprintf(
                                                fp2,
                                                b"RightLeadAtoms.Number         %i\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                NR * CGlobals::Ratomnum,
                                            );
                                        }
                                    } else if sp4 != NULL.cast::<::core::ffi::c_char>() {
                                        'port_c_scope_8107: {
                                            fprintf(
                                                fp2,
                                                b"%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut command0 as *mut ::core::ffi::c_char,
                                            );
                                            'port_c_scope_8338: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i <= CGlobals::Ratomnum {
                                                    'port_c_scope_8566: {
                                                        fgets(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                            asize10,
                                                            fp,
                                                        );
                                                        command0[strlen(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        )
                                                        .wrapping_sub(1 as size_t)
                                                            as usize] =
                                                            '\0' as i32 as ::core::ffi::c_char;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            num = 0 as ::core::ffi::c_int;
                                            'port_c_scope_8340: {
                                                cell = 0 as ::core::ffi::c_int;
                                                while cell < NR {
                                                    'port_c_scope_8352: {
                                                        'port_c_scope_8353: {
                                                            i = 1 as ::core::ffi::c_int;
                                                            while i <= CGlobals::Ratomnum {
                                                                'port_c_scope_8357: {
                                                                    spe = *CGlobals::R_WhatSpecies
                                                                        .offset(i as isize);
                                                                    x = *(*CGlobals::Rxyz
                                                                        .offset(i as isize))
                                                                    .offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) + cell
                                                                        as ::core::ffi::c_double
                                                                        * CGlobals::Right_tv[3
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            [1 as ::core::ffi::c_int
                                                                                as usize];
                                                                    y = *(*CGlobals::Rxyz
                                                                        .offset(i as isize))
                                                                    .offset(
                                                                        2 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) + cell
                                                                        as ::core::ffi::c_double
                                                                        * CGlobals::Right_tv[3
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            [2 as ::core::ffi::c_int
                                                                                as usize];
                                                                    z = *(*CGlobals::Rxyz
                                                                        .offset(i as isize))
                                                                    .offset(
                                                                        3 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ) + cell
                                                                        as ::core::ffi::c_double
                                                                        * CGlobals::Right_tv[3
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            [3 as ::core::ffi::c_int
                                                                                as usize];
                                                                    num += 1;
                                                                    if CGlobals::coordinates_unit
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_8365: {
                                                                            fprintf(
                                                                                fp2,
                                                                                b" %4d %3s  %15.12f %15.12f %15.12f   %6.3f  %6.3f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                num,
                                                                                *CGlobals::SpeName.offset(spe as isize),
                                                                                x * BohrR,
                                                                                y * BohrR,
                                                                                z * BohrR,
                                                                                *(*CGlobals::Rdens.offset(i as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                                                *(*CGlobals::Rdens.offset(i as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                                            );
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_8366: {
                                                                            fprintf(
                                                                                fp2,
                                                                                b" %4d %3s  %15.12f %15.12f %15.12f   %6.3f  %6.3f\n\0"
                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                num,
                                                                                *CGlobals::SpeName.offset(spe as isize),
                                                                                x,
                                                                                y,
                                                                                z,
                                                                                *(*CGlobals::Rdens.offset(i as isize))
                                                                                    .offset(0 as ::core::ffi::c_int as isize),
                                                                                *(*CGlobals::Rdens.offset(i as isize))
                                                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    cell += 1;
                                                }
                                            }
                                            fprintf(
                                                fp2,
                                                b"RightLeadAtoms.SpeciesAndCoordinates>\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    } else if sp5 != NULL.cast::<::core::ffi::c_char>() {
                                        'port_c_scope_8110: {
                                            fprintf(
                                                fp2,
                                                b"%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut command0 as *mut ::core::ffi::c_char,
                                            );
                                            'port_c_scope_8126: {
                                                i = 1 as ::core::ffi::c_int;
                                                while i <= 2 as ::core::ffi::c_int {
                                                    'port_c_scope_8278: {
                                                        fgets(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                            asize10,
                                                            fp,
                                                        );
                                                        command0[strlen(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        )
                                                        .wrapping_sub(1 as size_t)
                                                            as usize] =
                                                            '\0' as i32 as ::core::ffi::c_char;
                                                        fprintf(
                                                            fp2,
                                                            b"%s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            'port_c_scope_8127: {
                                                i = 1 as ::core::ffi::c_int;
                                                while i <= 2 as ::core::ffi::c_int {
                                                    'port_c_scope_8240: {
                                                        fgets(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                            asize10,
                                                            fp,
                                                        );
                                                        command0[strlen(
                                                            &raw mut command0
                                                                as *mut ::core::ffi::c_char,
                                                        )
                                                        .wrapping_sub(1 as size_t)
                                                            as usize] =
                                                            '\0' as i32 as ::core::ffi::c_char;
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            if CGlobals::coordinates_unit == 0 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_8138: {
                                                    fprintf(
                                                        fp2,
                                                        b"  %15.12f %15.12f %15.12f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        NR as ::core::ffi::c_double
                                                            * CGlobals::Right_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize]
                                                            * BohrR,
                                                        NR as ::core::ffi::c_double
                                                            * CGlobals::Right_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize]
                                                            * BohrR,
                                                        NR as ::core::ffi::c_double
                                                            * CGlobals::Right_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize]
                                                            * BohrR,
                                                    );
                                                }
                                            } else {
                                                'port_c_scope_8139: {
                                                    fprintf(
                                                        fp2,
                                                        b"  %15.12f %15.12f %15.12f\n\0"
                                                            as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        NR as ::core::ffi::c_double
                                                            * CGlobals::Right_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [1 as ::core::ffi::c_int as usize],
                                                        NR as ::core::ffi::c_double
                                                            * CGlobals::Right_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [2 as ::core::ffi::c_int as usize],
                                                        NR as ::core::ffi::c_double
                                                            * CGlobals::Right_tv
                                                                [3 as ::core::ffi::c_int as usize]
                                                                [3 as ::core::ffi::c_int as usize],
                                                    );
                                                }
                                            }
                                            fprintf(
                                                fp2,
                                                b"RightLeadAtoms.UnitVectors>\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    } else {
                                        'port_c_scope_8111: {
                                            fprintf(
                                                fp2,
                                                b"%s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut command0 as *mut ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_8081: {
                                    po = 1 as ::core::ffi::c_int;
                                }
                            }
                        }
                        if !(po == 0 as ::core::ffi::c_int) {
                            break;
                        }
                    }
                    fclose(fp);
                }
            } else {
                'port_c_scope_8046: {
                    printf(
                        b"Could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *argv.offset(1 as ::core::ffi::c_int as isize),
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            fclose(fp2);
        }
    } else {
        'port_c_scope_8021: {
            printf(
                b"Could not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname2 as *mut ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn Find_Size_LeftLeads() -> ::core::ffi::c_int {
    static mut cell: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut spe1: ::core::ffi::c_int = 0;
    static mut spe2: ::core::ffi::c_int = 0;
    static mut Num_LCcell: ::core::ffi::c_int = 0;
    static mut Num_LLcell: ::core::ffi::c_int = 0;
    static mut Num_Lcell: ::core::ffi::c_int = 0;
    static mut TFNAN_p: ::core::ffi::c_int = 0;
    static mut TFNAN_c: ::core::ffi::c_int = 0;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut R: ::core::ffi::c_double = 0.;
    static mut r1: ::core::ffi::c_double = 0.;
    static mut r2: ::core::ffi::c_double = 0.;
    po = 0 as ::core::ffi::c_int;
    Num_LCcell = 0 as ::core::ffi::c_int;
    TFNAN_c = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_7114: {
            Num_LCcell += 1;
            TFNAN_p = TFNAN_c;
            TFNAN_c = 0 as ::core::ffi::c_int;
            'port_c_scope_7122: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::Catomnum {
                    'port_c_scope_7139: {
                        spe1 = *CGlobals::C_WhatSpecies.offset(i as isize);
                        r1 = *CGlobals::Spe_Atom_Cut1.offset(spe1 as isize);
                        'port_c_scope_7142: {
                            cell = 0 as ::core::ffi::c_int;
                            while cell < Num_LCcell {
                                'port_c_scope_7146: {
                                    'port_c_scope_7147: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= CGlobals::Latomnum {
                                            'port_c_scope_7151: {
                                                spe2 = *CGlobals::L_WhatSpecies.offset(j as isize);
                                                r2 = *CGlobals::Spe_Atom_Cut1.offset(spe2 as isize);
                                                dx = *(*CGlobals::Cxyz.offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Lxyz.offset(j as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Left_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize];
                                                dy = *(*CGlobals::Cxyz.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Lxyz.offset(j as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Left_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize];
                                                dz = *(*CGlobals::Cxyz.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Lxyz.offset(j as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Left_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize];
                                                R = sqrt(dx * dx + dy * dy + dz * dz);
                                                if R < r1 + r2 {
                                                    TFNAN_c += 1;
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                cell += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if TFNAN_c - TFNAN_p == 0 as ::core::ffi::c_int {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    Num_LCcell -= 1;
    po = 0 as ::core::ffi::c_int;
    Num_LLcell = 0 as ::core::ffi::c_int;
    TFNAN_c = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_6842: {
            Num_LLcell += 1;
            TFNAN_p = TFNAN_c;
            TFNAN_c = 0 as ::core::ffi::c_int;
            'port_c_scope_6851: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::Latomnum {
                    'port_c_scope_6870: {
                        spe1 = *CGlobals::L_WhatSpecies.offset(i as isize);
                        r1 = *CGlobals::Spe_Atom_Cut1.offset(spe1 as isize);
                        'port_c_scope_6873: {
                            cell = 0 as ::core::ffi::c_int;
                            while cell < Num_LLcell {
                                'port_c_scope_6877: {
                                    'port_c_scope_6878: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= CGlobals::Latomnum {
                                            'port_c_scope_6882: {
                                                spe2 = *CGlobals::L_WhatSpecies.offset(j as isize);
                                                r2 = *CGlobals::Spe_Atom_Cut1.offset(spe2 as isize);
                                                dx = *(*CGlobals::Lxyz.offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Lxyz.offset(j as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Left_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize];
                                                dy = *(*CGlobals::Lxyz.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Lxyz.offset(j as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Left_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize];
                                                dz = *(*CGlobals::Lxyz.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Lxyz.offset(j as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Left_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize];
                                                R = sqrt(dx * dx + dy * dy + dz * dz);
                                                if R < r1 + r2 {
                                                    TFNAN_c += 1;
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                cell += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if TFNAN_c - TFNAN_p == 0 as ::core::ffi::c_int {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    Num_LLcell = Num_LLcell - 2 as ::core::ffi::c_int;
    if Num_LLcell < Num_LCcell {
        Num_Lcell = Num_LCcell;
    } else {
        Num_Lcell = Num_LLcell;
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"************  Left lead  ************\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(b"  Minimum cell size of the left lead\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"    for the central region       = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        Num_LCcell,
    );
    printf(
        b"    in the left lead             = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        Num_LLcell,
    );
    printf(
        b"  Requested buffer size          = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Lbuffer,
    );
    printf(
        b"  Size of an adjusted left lead  = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        Num_Lcell + CGlobals::Lbuffer,
    );
    Num_Lcell = Num_Lcell + CGlobals::Lbuffer;
    return Num_Lcell;
}
unsafe extern "C" fn Find_Size_RightLeads() -> ::core::ffi::c_int {
    static mut cell: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut spe1: ::core::ffi::c_int = 0;
    static mut spe2: ::core::ffi::c_int = 0;
    static mut Num_RCcell: ::core::ffi::c_int = 0;
    static mut Num_RRcell: ::core::ffi::c_int = 0;
    static mut Num_Rcell: ::core::ffi::c_int = 0;
    static mut TFNAN_p: ::core::ffi::c_int = 0;
    static mut TFNAN_c: ::core::ffi::c_int = 0;
    static mut dx: ::core::ffi::c_double = 0.;
    static mut dy: ::core::ffi::c_double = 0.;
    static mut dz: ::core::ffi::c_double = 0.;
    static mut R: ::core::ffi::c_double = 0.;
    static mut r1: ::core::ffi::c_double = 0.;
    static mut r2: ::core::ffi::c_double = 0.;
    po = 0 as ::core::ffi::c_int;
    Num_RCcell = 0 as ::core::ffi::c_int;
    TFNAN_c = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_7746: {
            Num_RCcell += 1;
            TFNAN_p = TFNAN_c;
            TFNAN_c = 0 as ::core::ffi::c_int;
            'port_c_scope_7754: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::Catomnum {
                    'port_c_scope_7771: {
                        spe1 = *CGlobals::C_WhatSpecies.offset(i as isize);
                        r1 = *CGlobals::Spe_Atom_Cut1.offset(spe1 as isize);
                        'port_c_scope_7774: {
                            cell = 0 as ::core::ffi::c_int;
                            while cell < Num_RCcell {
                                'port_c_scope_7778: {
                                    'port_c_scope_7779: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= CGlobals::Ratomnum {
                                            'port_c_scope_7783: {
                                                spe2 = *CGlobals::R_WhatSpecies.offset(j as isize);
                                                r2 = *CGlobals::Spe_Atom_Cut1.offset(spe2 as isize);
                                                dx = *(*CGlobals::Cxyz.offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Rxyz.offset(j as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Right_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize];
                                                dy = *(*CGlobals::Cxyz.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Rxyz.offset(j as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Right_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize];
                                                dz = *(*CGlobals::Cxyz.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Rxyz.offset(j as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Right_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize];
                                                R = sqrt(dx * dx + dy * dy + dz * dz);
                                                if R < r1 + r2 {
                                                    TFNAN_c += 1;
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                cell += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if TFNAN_c - TFNAN_p == 0 as ::core::ffi::c_int {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    Num_RCcell -= 1;
    po = 0 as ::core::ffi::c_int;
    Num_RRcell = 0 as ::core::ffi::c_int;
    TFNAN_c = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_7475: {
            Num_RRcell += 1;
            TFNAN_p = TFNAN_c;
            TFNAN_c = 0 as ::core::ffi::c_int;
            'port_c_scope_7484: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::Ratomnum {
                    'port_c_scope_7503: {
                        spe1 = *CGlobals::R_WhatSpecies.offset(i as isize);
                        r1 = *CGlobals::Spe_Atom_Cut1.offset(spe1 as isize);
                        'port_c_scope_7506: {
                            cell = 0 as ::core::ffi::c_int;
                            while cell < Num_RRcell {
                                'port_c_scope_7510: {
                                    'port_c_scope_7511: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= CGlobals::Ratomnum {
                                            'port_c_scope_7515: {
                                                spe2 = *CGlobals::R_WhatSpecies.offset(j as isize);
                                                r2 = *CGlobals::Spe_Atom_Cut1.offset(spe2 as isize);
                                                dx = *(*CGlobals::Rxyz.offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Rxyz.offset(j as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Right_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [1 as ::core::ffi::c_int as usize];
                                                dy = *(*CGlobals::Rxyz.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Rxyz.offset(j as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Right_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [2 as ::core::ffi::c_int as usize];
                                                dz = *(*CGlobals::Rxyz.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    - *(*CGlobals::Rxyz.offset(j as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize)
                                                    - cell as ::core::ffi::c_double
                                                        * CGlobals::Right_tv
                                                            [3 as ::core::ffi::c_int as usize]
                                                            [3 as ::core::ffi::c_int as usize];
                                                R = sqrt(dx * dx + dy * dy + dz * dz);
                                                if R < r1 + r2 {
                                                    TFNAN_c += 1;
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                cell += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if TFNAN_c - TFNAN_p == 0 as ::core::ffi::c_int {
                po = 1 as ::core::ffi::c_int;
            }
        }
        if !(po == 0 as ::core::ffi::c_int) {
            break;
        }
    }
    Num_RRcell = Num_RRcell - 2 as ::core::ffi::c_int;
    if Num_RRcell < Num_RCcell {
        Num_Rcell = Num_RCcell;
    } else {
        Num_Rcell = Num_RRcell;
    }
    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"************  Right lead  ************\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    printf(b"  Minimum cell size of the right lead\n\0" as *const u8 as *const ::core::ffi::c_char);
    printf(
        b"    for the central region       = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        Num_RCcell,
    );
    printf(
        b"    in the right lead            = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        Num_RRcell,
    );
    printf(
        b"  Requested buffer size          = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Rbuffer,
    );
    printf(
        b"  Size of an adjusted left lead  = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
        Num_Rcell + CGlobals::Rbuffer,
    );
    Num_Rcell = Num_Rcell + CGlobals::Rbuffer;
    return Num_Rcell;
}
unsafe extern "C" fn Input_NEGF(mut argv: *mut *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut r_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut r_vec2: [::core::ffi::c_double; 20] = [0.; 20];
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut Species: [::core::ffi::c_char; 20] = [0; 20];
    let mut c: ::core::ffi::c_char = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut DirPAO: [::core::ffi::c_char; asize10 as usize] = [0; asize10 as usize];
    let mut ExtPAO: [::core::ffi::c_char; asize10 as usize] = ::core::mem::transmute::<
        [u8; asize10 as usize],
        [::core::ffi::c_char; asize10 as usize],
    >(
        *b".pao\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut FN_PAO: [::core::ffi::c_char; asize10 as usize] = [0; asize10 as usize];
    printf(
        b"\n*******************************************\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"  This program adjusts the size of leads.  \n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"*******************************************\n\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    input_open(*argv.offset(1 as ::core::ffi::c_int as isize));
    sprintf(
        &raw mut DirPAO as *mut ::core::ffi::c_char,
        b"%s/PAO/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFT_DATA_PATH as *mut ::core::ffi::c_char,
    );
    input_int(
        b"Species.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SpeciesNum,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::SpeciesNum <= 0 as ::core::ffi::c_int {
        'port_c_scope_6671: {
            printf(b"Species.Number may be wrong.\n\0" as *const u8 as *const ::core::ffi::c_char);
            po += 1;
        }
    }
    CGlobals::SpeName = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_3436: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_6635: {
                let fresh0 = &raw mut *CGlobals::SpeName.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_long>() as size_t)
                        .wrapping_mul(asize10 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    CGlobals::SpeBasis = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_3438: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_6597: {
                let fresh1 = &raw mut *CGlobals::SpeBasis.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(asize10 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    CGlobals::SpeBasisName = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_3440: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_6559: {
                let fresh2 = &raw mut *CGlobals::SpeBasisName.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(asize10 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    CGlobals::SpeVPS = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_3442: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_6520: {
                let fresh3 = &raw mut *CGlobals::SpeVPS.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(asize10 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    CGlobals::Spe_Num_Basis = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_3444: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_6482: {
                let fresh4 = &raw mut *CGlobals::Spe_Num_Basis.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(6 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    CGlobals::Spe_Num_CBasis = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_3446: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_6444: {
                let fresh5 = &raw mut *CGlobals::Spe_Num_CBasis.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(6 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    CGlobals::Spe_MaxL_Basis = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::Spe_Atom_Cut1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut ::core::ffi::c_double;
    fp = input_find(b"<Definition.of.Atomic.Species\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_5893: {
            'port_c_scope_5894: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_5916: {
                        fscanf(
                            fp,
                            b"%s %s %s\0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::SpeName.offset(i as isize),
                            *CGlobals::SpeBasis.offset(i as isize),
                            *CGlobals::SpeVPS.offset(i as isize),
                        );
                        SpeciesString2int(i);
                    }
                    i += 1;
                }
            }
            if input_last(
                b"Definition.of.Atomic.Species>\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                'port_c_scope_5897: {
                    printf(
                        b"Format error for Definition.of.Atomic.Species\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    if print_std == 1 as ::core::ffi::c_int {
        'port_c_scope_5832: {
            'port_c_scope_5833: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_5837: {
                        printf(
                            b"<Input_std>  %i Name  %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *CGlobals::SpeName.offset(i as isize),
                        );
                        printf(
                            b"<Input_std>  %i Basis %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *CGlobals::SpeBasis.offset(i as isize),
                        );
                        printf(
                            b"<Input_std>  %i VPS   %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *CGlobals::SpeVPS.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Recursion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"Cluster\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"Band\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"NEGF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"DC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[5 as ::core::ffi::c_int as usize] =
        b"GDC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[6 as ::core::ffi::c_int as usize] =
        b"Cluster-DIIS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[7 as ::core::ffi::c_int as usize] =
        b"Krylov\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[8 as ::core::ffi::c_int as usize] =
        b"Cluster2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[9 as ::core::ffi::c_int as usize] =
        b"EGAC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[10 as ::core::ffi::c_int as usize] =
        b"DC-LNO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[11 as ::core::ffi::c_int as usize] =
        b"Cluster-LNO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    i_vec[5 as ::core::ffi::c_int as usize] = 6 as ::core::ffi::c_int;
    i_vec[6 as ::core::ffi::c_int as usize] = 7 as ::core::ffi::c_int;
    i_vec[7 as ::core::ffi::c_int as usize] = 8 as ::core::ffi::c_int;
    i_vec[8 as ::core::ffi::c_int as usize] = 9 as ::core::ffi::c_int;
    i_vec[9 as ::core::ffi::c_int as usize] = 10 as ::core::ffi::c_int;
    i_vec[10 as ::core::ffi::c_int as usize] = 11 as ::core::ffi::c_int;
    i_vec[11 as ::core::ffi::c_int as usize] = 12 as ::core::ffi::c_int;
    input_string2int(
        b"scf.EigenvalueSolver\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Solver,
        12 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::Solver != 4 as ::core::ffi::c_int {
        'port_c_scope_3780: {
            printf(
                b"Plese set NEGF for scf.EigenvalueSolve\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    } else {
        'port_c_scope_3781: {
            input_int(
                b"Atoms.Number\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Catomnum,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::Catomnum <= 0 as ::core::ffi::c_int {
                'port_c_scope_5609: {
                    printf(
                        b"Atoms.Number may be wrong.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            input_int(
                b"LeftLeadAtoms.Number\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Latomnum,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::Latomnum <= 0 as ::core::ffi::c_int {
                'port_c_scope_5587: {
                    printf(
                        b"LeftLeadAtoms.Number may be wrong.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            input_int(
                b"RightLeadAtoms.Number\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ratomnum,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::Ratomnum <= 0 as ::core::ffi::c_int {
                'port_c_scope_5565: {
                    printf(
                        b"RightLeadAtoms.Number may be wrong.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            CGlobals::atomnum = CGlobals::Catomnum + CGlobals::Latomnum + CGlobals::Ratomnum;
            CGlobals::C_WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Catomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::L_WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Latomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::R_WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Ratomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Cxyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Catomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3793: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::Catomnum {
                    'port_c_scope_5474: {
                        let fresh6 = &raw mut *CGlobals::Cxyz.offset(ct_AN as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::Lxyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Latomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3795: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::Latomnum {
                    'port_c_scope_5433: {
                        let fresh7 = &raw mut *CGlobals::Lxyz.offset(ct_AN as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::Rxyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Ratomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3797: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::Ratomnum {
                    'port_c_scope_5392: {
                        let fresh8 = &raw mut *CGlobals::Rxyz.offset(ct_AN as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::Cdens = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Catomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3799: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::Catomnum {
                    'port_c_scope_5351: {
                        let fresh9 = &raw mut *CGlobals::Cdens.offset(ct_AN as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::Ldens = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Latomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3801: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::Latomnum {
                    'port_c_scope_5310: {
                        let fresh10 = &raw mut *CGlobals::Ldens.offset(ct_AN as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::Rdens = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Ratomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3803: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::Ratomnum {
                    'port_c_scope_5267: {
                        let fresh11 = &raw mut *CGlobals::Rdens.offset(ct_AN as isize);
                        *fresh11 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            input_string2int(
                b"Atoms.SpeciesAndCoordinates.Unit\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::coordinates_unit,
                2 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
            fp = input_find(
                b"<Atoms.SpeciesAndCoordinates\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_5074: {
                    'port_c_scope_5075: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Catomnum {
                            'port_c_scope_5098: {
                                fscanf(
                                    fp,
                                    b"%i %s %lf %lf %lf %lf %lf\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut Species,
                                    (*CGlobals::Cxyz.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Cxyz.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Cxyz.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Cdens.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Cdens.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                *CGlobals::C_WhatSpecies.offset(i as isize) =
                                    Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                if i != j {
                                    'port_c_scope_5124: {
                                        printf(
                                            b"Error of sequential number %i in <Atoms.SpeciesAndCoordinates\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            j,
                                        );
                                        po += 1;
                                    }
                                }
                                if print_std == 1 as ::core::ffi::c_int {
                                    'port_c_scope_5104: {
                                        printf(
                                            b"<Input_std>  ct_AN=%2d C_WhatSpecies=%2d\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            i,
                                            *CGlobals::C_WhatSpecies.offset(i as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"Atoms.SpeciesAndCoordinates>\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_5078: {
                            printf(
                                b"Format error for Atoms.SpeciesAndCoordinates\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            fp = input_find(
                b"<LeftLeadAtoms.SpeciesAndCoordinates\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_4925: {
                    'port_c_scope_4926: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Latomnum {
                            'port_c_scope_4949: {
                                fscanf(
                                    fp,
                                    b"%i %s %lf %lf %lf %lf %lf\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut Species,
                                    (*CGlobals::Lxyz.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Lxyz.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Lxyz.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Ldens.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Ldens.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                *CGlobals::L_WhatSpecies.offset(i as isize) =
                                    Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                if i != j {
                                    'port_c_scope_4974: {
                                        printf(
                                            b"Error of sequential number %i in <LeftLeadAtoms.SpeciesAndCoordinates\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            j,
                                        );
                                        po += 1;
                                    }
                                }
                                if print_std == 1 as ::core::ffi::c_int {
                                    'port_c_scope_4955: {
                                        printf(
                                            b"<Input_std> L_AN=%2d L_WhatSpecies=%2d\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            i,
                                            *CGlobals::L_WhatSpecies.offset(i as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"LeftLeadAtoms.SpeciesAndCoordinates>\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_4929: {
                            printf(
                                b"Format error for LeftLeadAtoms.SpeciesAndCoordinates\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            fp = input_find(
                b"<RightLeadAtoms.SpeciesAndCoordinates\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_4597: {
                    'port_c_scope_4598: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Ratomnum {
                            'port_c_scope_4620: {
                                fscanf(
                                    fp,
                                    b"%i %s %lf %lf %lf %lf %lf\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut Species,
                                    (*CGlobals::Rxyz.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Rxyz.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Rxyz.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Rdens.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::Rdens.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                *CGlobals::R_WhatSpecies.offset(i as isize) =
                                    Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                if i != j {
                                    'port_c_scope_4647: {
                                        printf(
                                            b"Error of sequential number %i in <RightLeadAtoms.SpeciesAndCoordinates\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            j,
                                        );
                                        po += 1;
                                    }
                                }
                                if print_std == 1 as ::core::ffi::c_int {
                                    'port_c_scope_4626: {
                                        printf(
                                            b"<Input_std> R_AN=%2d R_WhatSpecies=%2d\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            i,
                                            *CGlobals::R_WhatSpecies.offset(i as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"RightLeadAtoms.SpeciesAndCoordinates>\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_4601: {
                            printf(
                                b"Format error for RightLeadAtoms.SpeciesAndCoordinates\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            if CGlobals::coordinates_unit == 0 as ::core::ffi::c_int {
                'port_c_scope_4357: {
                    'port_c_scope_4358: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Catomnum {
                            'port_c_scope_4518: {
                                *(*CGlobals::Cxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::Cxyz
                                    .offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Cxyz.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::Cxyz
                                    .offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Cxyz.offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize) = *(*CGlobals::Cxyz
                                    .offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                    / BohrR;
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_4359: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Latomnum {
                            'port_c_scope_4442: {
                                *(*CGlobals::Lxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::Lxyz
                                    .offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Lxyz.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::Lxyz
                                    .offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Lxyz.offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize) = *(*CGlobals::Lxyz
                                    .offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                    / BohrR;
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_4360: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Latomnum {
                            'port_c_scope_4364: {
                                *(*CGlobals::Rxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::Rxyz
                                    .offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Rxyz.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::Rxyz
                                    .offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Rxyz.offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize) = *(*CGlobals::Rxyz
                                    .offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                    / BohrR;
                            }
                            i += 1;
                        }
                    }
                }
            }
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            input_string2int(
                b"Atoms.UnitVectors.Unit\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::unitvector_unit,
                2 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
            fp = input_find(b"<Atoms.Unitvectors\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_4236: {
                    'port_c_scope_4237: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_4259: {
                                fscanf(
                                    fp,
                                    b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut CGlobals::tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"Atoms.Unitvectors>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_4240: {
                            printf(
                                b"Format error for Atoms.Unitvectors\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            fp = input_find(
                b"<LeftLeadAtoms.Unitvectors\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_4162: {
                    'port_c_scope_4163: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_4186: {
                                fscanf(
                                    fp,
                                    b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut CGlobals::Left_tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::Left_tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::Left_tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"LeftLeadAtoms.Unitvectors>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_4166: {
                            printf(
                                b"Format error for LeftLeadAtoms.Unitvectors\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            fp = input_find(
                b"<RightLeadAtoms.Unitvectors\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_4085: {
                    'port_c_scope_4086: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_4109: {
                                fscanf(
                                    fp,
                                    b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut CGlobals::Right_tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::Right_tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::Right_tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"RightLeadAtoms.Unitvectors>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_4089: {
                            printf(
                                b"Format error for RightLeadAtoms.Unitvectors\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            if CGlobals::unitvector_unit == 0 as ::core::ffi::c_int {
                'port_c_scope_3846: {
                    'port_c_scope_3847: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_4008: {
                                CGlobals::tv[i as usize][1 as ::core::ffi::c_int as usize] =
                                    CGlobals::tv[i as usize][1 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::tv[i as usize][2 as ::core::ffi::c_int as usize] =
                                    CGlobals::tv[i as usize][2 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::tv[i as usize][3 as ::core::ffi::c_int as usize] =
                                    CGlobals::tv[i as usize][3 as ::core::ffi::c_int as usize]
                                        / BohrR;
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_3848: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_3933: {
                                CGlobals::Left_tv[i as usize][1 as ::core::ffi::c_int as usize] =
                                    CGlobals::Left_tv[i as usize][1 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::Left_tv[i as usize][2 as ::core::ffi::c_int as usize] =
                                    CGlobals::Left_tv[i as usize][2 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::Left_tv[i as usize][3 as ::core::ffi::c_int as usize] =
                                    CGlobals::Left_tv[i as usize][3 as ::core::ffi::c_int as usize]
                                        / BohrR;
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_3849: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_3853: {
                                CGlobals::Right_tv[i as usize][1 as ::core::ffi::c_int as usize] =
                                    CGlobals::Right_tv[i as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::Right_tv[i as usize][2 as ::core::ffi::c_int as usize] =
                                    CGlobals::Right_tv[i as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                        / BohrR;
                                CGlobals::Right_tv[i as usize][3 as ::core::ffi::c_int as usize] =
                                    CGlobals::Right_tv[i as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                        / BohrR;
                            }
                            i += 1;
                        }
                    }
                }
            }
            input_int(
                b"Buffer.Size.LeftLead\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Lbuffer,
                1 as ::core::ffi::c_int,
            );
            input_int(
                b"Buffer.Size.RightLead\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Rbuffer,
                1 as ::core::ffi::c_int,
            );
        }
    }
    input_close();
    if po > 0 as ::core::ffi::c_int || input_errorCount() > 0 as ::core::ffi::c_int {
        'port_c_scope_3752: {
            printf(b"errors in the inputfile\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(1 as ::core::ffi::c_int);
        }
    }
    printf(
        b"<Input_NEGF>  Your input file was normally read.\n\0" as *const u8
            as *const ::core::ffi::c_char,
    );
    printf(
        b"<Input_NEGF>  The system includes %i species and %i atoms.\n\0" as *const u8
            as *const ::core::ffi::c_char,
        CGlobals::SpeciesNum,
        CGlobals::atomnum,
    );
    'port_c_scope_3481: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_3485: {
                fnjoint2(
                    &raw mut DirPAO as *mut ::core::ffi::c_char,
                    *CGlobals::SpeBasisName.offset(spe as isize) as *mut ::core::ffi::c_char,
                    &raw mut ExtPAO as *mut ::core::ffi::c_char,
                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                );
                fp = fopen(
                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp != NULL.cast::<FILE>() {
                    'port_c_scope_3489: {
                        input_open(&raw mut FN_PAO as *mut ::core::ffi::c_char);
                        input_double(
                            b"radial.cutoff.pao\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::Spe_Atom_Cut1.offset(spe as isize)
                                as *mut ::core::ffi::c_double,
                            0.0f64,
                        );
                        input_close();
                        fclose(fp);
                        printf(
                            b"<Input_NEGF>  PAOs of species %s were normally found.\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            *CGlobals::SpeName.offset(spe as isize),
                        );
                        printf(
                            b"<Input_NEGF>  rcut of PAOs of species %s = %5.3f (Bohr)\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            *CGlobals::SpeName.offset(spe as isize),
                            *CGlobals::Spe_Atom_Cut1.offset(spe as isize),
                        );
                    }
                } else {
                    'port_c_scope_3490: {
                        printf(
                            b"Could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut FN_PAO as *mut ::core::ffi::c_char,
                        );
                        exit(1 as ::core::ffi::c_int);
                    }
                }
            }
            spe += 1;
        }
    };
}
unsafe extern "C" fn SpeciesString2int(mut p: ::core::ffi::c_int) {
    static mut i: ::core::ffi::c_int = 0;
    static mut l: ::core::ffi::c_int = 0;
    static mut n: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut cstr: [::core::ffi::c_char; asize10 as usize] = [0; asize10 as usize];
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    loop {
        c = *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize);
        if !(c as ::core::ffi::c_int != '\0' as i32) {
            break;
        }
        'port_c_scope_6319: {
            if c as ::core::ffi::c_int == '-' as i32 {
                po = 1 as ::core::ffi::c_int;
            }
            if po == 0 as ::core::ffi::c_int {
                *(*CGlobals::SpeBasisName.offset(p as isize)).offset(i as isize) =
                    *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize);
            }
            i += 1;
        }
    }
    if print_std == 1 as ::core::ffi::c_int {
        'port_c_scope_6303: {
            printf(
                b"<Input_std>  SpeBasisName=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *CGlobals::SpeBasisName.offset(p as isize),
            );
        }
    }
    'port_c_scope_5936: {
        l = 0 as ::core::ffi::c_int;
        while l < 5 as ::core::ffi::c_int {
            'port_c_scope_6282: {
                *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize) =
                    0 as ::core::ffi::c_int;
            }
            l += 1;
        }
    }
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    loop {
        c = *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize);
        if !(c as ::core::ffi::c_int != '\0' as i32) {
            break;
        }
        'port_c_scope_6016: {
            if po == 1 as ::core::ffi::c_int {
                'port_c_scope_6042: {
                    if c as ::core::ffi::c_int == 's' as i32 {
                        'port_c_scope_6045: {
                            l = 0 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'p' as i32 {
                        'port_c_scope_6048: {
                            l = 1 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'd' as i32 {
                        'port_c_scope_6051: {
                            l = 2 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'f' as i32 {
                        'port_c_scope_6054: {
                            l = 3 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_6055: {
                            if n == 0 as ::core::ffi::c_int {
                                'port_c_scope_6058: {
                                    cstr[0 as ::core::ffi::c_int as usize] = c;
                                    cstr[1 as ::core::ffi::c_int as usize] =
                                        '\0' as i32 as ::core::ffi::c_char;
                                    *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                        .offset(l as isize) =
                                        atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                    *(*CGlobals::Spe_Num_CBasis.offset(p as isize))
                                        .offset(l as isize) =
                                        atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                    n += 1;
                                }
                            } else if n == 1 as ::core::ffi::c_int {
                                'port_c_scope_6061: {
                                    cstr[0 as ::core::ffi::c_int as usize] = c;
                                    cstr[1 as ::core::ffi::c_int as usize] =
                                        '\0' as i32 as ::core::ffi::c_char;
                                    *(*CGlobals::Spe_Num_CBasis.offset(p as isize))
                                        .offset(l as isize) =
                                        atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                    if *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                        .offset(l as isize)
                                        < *(*CGlobals::Spe_Num_CBasis.offset(p as isize))
                                            .offset(l as isize)
                                    {
                                        'port_c_scope_6083: {
                                            printf(
                                                b"# of contracted orbitals are larger than # of primitive oribitals\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            exit(1 as ::core::ffi::c_int);
                                        }
                                    }
                                    n += 1;
                                }
                            } else {
                                'port_c_scope_6062: {
                                    printf(
                                        b"Format error in Definition of Atomic Species\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    exit(1 as ::core::ffi::c_int);
                                }
                            }
                        }
                    }
                }
            }
            if *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize) as ::core::ffi::c_int
                == '-' as i32
            {
                po = 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    'port_c_scope_5940: {
        l = 0 as ::core::ffi::c_int;
        while l < 5 as ::core::ffi::c_int {
            'port_c_scope_5944: {
                if *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize)
                    != 0 as ::core::ffi::c_int
                {
                    *CGlobals::Spe_MaxL_Basis.offset(p as isize) = l;
                }
                if print_std == 1 as ::core::ffi::c_int {
                    'port_c_scope_5948: {
                        printf(
                            b"<Input_std>  p=%2d l=%2d %2d %2d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            p,
                            l,
                            *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize),
                            *(*CGlobals::Spe_Num_CBasis.offset(p as isize)).offset(l as isize),
                        );
                    }
                }
            }
            l += 1;
        }
    };
}
unsafe extern "C" fn Species2int(mut Species: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    static mut i: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    while i < CGlobals::SpeciesNum && po == 0 as ::core::ffi::c_int {
        'port_c_scope_4717: {
            if SEQ(
                Species,
                *CGlobals::SpeName.offset(i as isize) as *mut ::core::ffi::c_char,
            ) == 1 as ::core::ffi::c_int
            {
                'port_c_scope_4728: {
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
        'port_c_scope_4687: {
            printf(
                b"%s is an invalid species name in Atoms.SpeciesAndCoordinates\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Species,
            );
            printf(b"Please check your input file\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(1 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn SEQ(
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
        'port_c_scope_4762: {
            'port_c_scope_4767: {
                i = 0 as ::core::ffi::c_int;
                while i <= l1 - 1 as ::core::ffi::c_int {
                    'port_c_scope_4771: {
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
unsafe extern "C" fn fnjoint2(
    mut name1: *mut ::core::ffi::c_char,
    mut name2: *mut ::core::ffi::c_char,
    mut name3: *mut ::core::ffi::c_char,
    mut name4: *mut ::core::ffi::c_char,
) {
    let mut f1: *mut ::core::ffi::c_char = name1 as *mut ::core::ffi::c_char;
    let mut f2: *mut ::core::ffi::c_char = name2 as *mut ::core::ffi::c_char;
    let mut f3: *mut ::core::ffi::c_char = name3 as *mut ::core::ffi::c_char;
    let mut f4: *mut ::core::ffi::c_char = name4 as *mut ::core::ffi::c_char;
    while *f1 != 0 {
        'port_c_scope_3699: {
            *f4 = *f1;
            let fresh12 = f1;
            f1 = f1.offset(1);
            *fresh12;
            let fresh13 = f4;
            f4 = f4.offset(1);
            *fresh13;
        }
    }
    while *f2 != 0 {
        'port_c_scope_3672: {
            *f4 = *f2;
            let fresh14 = f2;
            f2 = f2.offset(1);
            *fresh14;
            let fresh15 = f4;
            f4 = f4.offset(1);
            *fresh15;
        }
    }
    while *f3 != 0 {
        'port_c_scope_3648: {
            *f4 = *f3;
            let fresh16 = f3;
            f3 = f3.offset(1);
            *fresh16;
            let fresh17 = f4;
            f4 = f4.offset(1);
            *fresh17;
        }
    }
    *f4 = *f3;
}
unsafe extern "C" fn FreeArrays() {
    static mut i: ::core::ffi::c_int = 0;
    static mut ct_AN: ::core::ffi::c_int = 0;
    static mut spe: ::core::ffi::c_int = 0;
    free(CGlobals::C_WhatSpecies as *mut ::core::ffi::c_void);
    free(CGlobals::L_WhatSpecies as *mut ::core::ffi::c_void);
    free(CGlobals::R_WhatSpecies as *mut ::core::ffi::c_void);
    'port_c_scope_9302: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_9671: {
                free(*CGlobals::Spe_Num_Basis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Num_Basis as *mut ::core::ffi::c_void);
    'port_c_scope_9304: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_9642: {
                free(*CGlobals::Spe_Num_CBasis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Num_CBasis as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_MaxL_Basis as *mut ::core::ffi::c_void);
    'port_c_scope_9307: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::Catomnum {
            'port_c_scope_9607: {
                free(*CGlobals::Cxyz.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::Cxyz as *mut ::core::ffi::c_void);
    'port_c_scope_9309: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::Latomnum {
            'port_c_scope_9578: {
                free(*CGlobals::Lxyz.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::Lxyz as *mut ::core::ffi::c_void);
    'port_c_scope_9311: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::Ratomnum {
            'port_c_scope_9549: {
                free(*CGlobals::Rxyz.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::Rxyz as *mut ::core::ffi::c_void);
    'port_c_scope_9313: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::Catomnum {
            'port_c_scope_9520: {
                free(*CGlobals::Cdens.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::Cdens as *mut ::core::ffi::c_void);
    'port_c_scope_9315: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::Latomnum {
            'port_c_scope_9491: {
                free(*CGlobals::Ldens.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::Ldens as *mut ::core::ffi::c_void);
    'port_c_scope_9317: {
        ct_AN = 0 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::Ratomnum {
            'port_c_scope_9461: {
                free(*CGlobals::Rdens.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
            }
            ct_AN += 1;
        }
    }
    free(CGlobals::Rdens as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Atom_Cut1 as *mut ::core::ffi::c_void);
    'port_c_scope_9320: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_9426: {
                free(*CGlobals::SpeName.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeName as *mut ::core::ffi::c_void);
    'port_c_scope_9322: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_9397: {
                free(*CGlobals::SpeBasis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeBasis as *mut ::core::ffi::c_void);
    'port_c_scope_9324: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_9368: {
                free(*CGlobals::SpeBasisName.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeBasisName as *mut ::core::ffi::c_void);
    'port_c_scope_9326: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_9338: {
                free(*CGlobals::SpeVPS.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeVPS as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    pub(super) static mut atomnum: ::core::ffi::c_int = 0;
    pub(super) static mut Catomnum: ::core::ffi::c_int = 0;
    pub(super) static mut Ratomnum: ::core::ffi::c_int = 0;
    pub(super) static mut Latomnum: ::core::ffi::c_int = 0;
    pub(super) static mut SpeciesNum: ::core::ffi::c_int = 0;
    pub(super) static mut coordinates_unit: ::core::ffi::c_int = 0;
    pub(super) static mut unitvector_unit: ::core::ffi::c_int = 0;
    pub(super) static mut Rbuffer: ::core::ffi::c_int = 0;
    pub(super) static mut Lbuffer: ::core::ffi::c_int = 0;
    pub(super) static mut Solver: ::core::ffi::c_int = 0;
    pub(super) static mut C_WhatSpecies: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut L_WhatSpecies: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut R_WhatSpecies: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub(super) static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub(super) static mut Cxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut Lxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut Rxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut Cdens: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut Ldens: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut Rdens: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub(super) static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub(super) static mut SpeName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub(super) static mut SpeBasis: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub(super) static mut SpeBasisName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub(super) static mut SpeVPS: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut DFT_DATA_PATH: [::core::ffi::c_char; super::YOUSO10 as usize] =
        [0; super::YOUSO10 as usize];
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

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
