// Original source: source/GetOrbital.c, compiled without -DSIGMAEK.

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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn fgetc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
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
pub type kSpin = Option<unsafe extern "C" fn() -> ::core::ffi::c_int>;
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

pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const asize10: ::core::ffi::c_int = 10 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Classify_OrbNum(
    mut ClaOrb: *mut *mut ::core::ffi::c_int,
    mut An2Spe: *mut *mut ::core::ffi::c_char,
    mut Print_AtomInfo: ::core::ffi::c_int,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fnm: [::core::ffi::c_char; 21] = [0; 21];
    let mut fname_atominfo: [::core::ffi::c_char; 256] = [0; 256];
    let mut c: ::core::ffi::c_char = 0;
    let mut buf: [::core::ffi::c_char; 256] = [0; 256];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut d0: ::core::ffi::c_double = 0.;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut TNO_MAX: ::core::ffi::c_int = 0;
    let mut WhatSpecies: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut SpeciesNum: ::core::ffi::c_int = 0;
    let mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut SpeName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut SpeBasis: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_char>();
    let mut SpeAtom: [::core::ffi::c_char; asize10 as usize] = [0; asize10 as usize];
    let mut Name_Angular: [[*mut ::core::ffi::c_char; 9]; 6] =
        [[::core::ptr::null_mut::<::core::ffi::c_char>(); 9]; 6];
    Name_Angular[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"s          \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"px         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"py         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"pz         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"d3z^2-r^2  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"dx^2-y^2   \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"dxy        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"dxz        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"dyz        \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"f5z^2-3r^2 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"f5xz^2-xr^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"f5yz^2-yr^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"fzx^2-zy^2 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"fxyz       \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        b"fx^3-3*xy^2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
        b"f3yx^2-y^3 \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        b"g1         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        b"g2         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        b"g3         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        b"g4         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        b"g5         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        b"g6         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
        b"g7         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][7 as ::core::ffi::c_int as usize] =
        b"g8         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    Name_Angular[4 as ::core::ffi::c_int as usize][8 as ::core::ffi::c_int as usize] =
        b"g9         \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    strcpy(
        &raw mut fnm as *mut ::core::ffi::c_char,
        b"temporal_12345.input\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_open(&raw mut fnm as *mut ::core::ffi::c_char);
    input_int(
        b"Species.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut SpeciesNum,
        0 as ::core::ffi::c_int,
    );
    SpeName = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul(SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_9037: {
        i = 0 as ::core::ffi::c_int;
        while i < SpeciesNum {
            'port_c_scope_9956: {
                let fresh0 = &raw mut *SpeName.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(asize10 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    SpeBasis = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul(SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_char;
    'port_c_scope_9039: {
        i = 0 as ::core::ffi::c_int;
        while i < SpeciesNum {
            'port_c_scope_9918: {
                let fresh1 = &raw mut *SpeBasis.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                        .wrapping_mul(20 as size_t),
                ) as *mut ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    Spe_Num_Basis = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_9041: {
        i = 0 as ::core::ffi::c_int;
        while i < SpeciesNum {
            'port_c_scope_9880: {
                let fresh2 = &raw mut *Spe_Num_Basis.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(6 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    fp = input_find(b"<Definition.of.Atomic.Species\0" as *const u8 as *const ::core::ffi::c_char);
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_9814: {
            'port_c_scope_9815: {
                i = 0 as ::core::ffi::c_int;
                while i < SpeciesNum {
                    'port_c_scope_9819: {
                        fscanf(
                            fp,
                            b"%s %s %s\0" as *const u8 as *const ::core::ffi::c_char,
                            *SpeName.offset(i as isize),
                            *SpeBasis.offset(i as isize),
                            &raw mut buf as *mut ::core::ffi::c_char,
                        );
                        SpeciesString2int(i, SpeName, SpeBasis, Spe_Num_Basis);
                    }
                    i += 1;
                }
            }
        }
    }
    WhatSpecies = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    fp = input_find(b"<Atoms.SpeciesAndCoordinates\0" as *const u8 as *const ::core::ffi::c_char);
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_9659: {
            'port_c_scope_9660: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_9664: {
                        fscanf(
                            fp,
                            b"%d %s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            &raw mut SpeAtom as *mut ::core::ffi::c_char,
                        );
                        strcpy(
                            *An2Spe.offset(i as isize),
                            &raw mut SpeAtom as *mut ::core::ffi::c_char,
                        );
                        loop {
                            c = fgetc(fp) as ::core::ffi::c_char;
                            if !(c as ::core::ffi::c_int != '\n' as i32) {
                                break;
                            }
                            'port_c_scope_9736: {}
                        }
                        j = 0 as ::core::ffi::c_int;
                        po = 0 as ::core::ffi::c_int;
                        while j < SpeciesNum && po == 0 as ::core::ffi::c_int {
                            'port_c_scope_9690: {
                                if SEQ(
                                    &raw mut SpeAtom as *mut ::core::ffi::c_char,
                                    *SpeName.offset(j as isize) as *mut ::core::ffi::c_char,
                                ) == 1 as ::core::ffi::c_int
                                {
                                    po = 1 as ::core::ffi::c_int;
                                }
                                if po == 0 as ::core::ffi::c_int {
                                    j += 1;
                                }
                            }
                        }
                        if po == 1 as ::core::ffi::c_int {
                            'port_c_scope_9674: {
                                *WhatSpecies.offset(i as isize) = j;
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
    }
    input_close();
    if Print_AtomInfo == 1 as ::core::ffi::c_int {
        'port_c_scope_9410: {
            strcpy(
                &raw mut fname_atominfo as *mut ::core::ffi::c_char,
                &raw mut CGlobals::fname_out as *mut ::core::ffi::c_char,
            );
            strcat(
                &raw mut fname_atominfo as *mut ::core::ffi::c_char,
                b".atominfo\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                &raw mut fname_atominfo as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            fprintf(
                fp1,
                b"############ CELL INFO ####################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b" %10.6lf %10.6lf %10.6lf \n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b" %10.6lf %10.6lf %10.6lf \n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b" %10.6lf %10.6lf %10.6lf \n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            fprintf(fp1, b"  \n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp1,
                b"############ ATOM INFO ####################\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"          s    p    d    f    -       \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            'port_c_scope_9421: {
                i = 0 as ::core::ffi::c_int;
                while i < SpeciesNum {
                    'port_c_scope_9434: {
                        fprintf(
                            fp1,
                            b"     %2s\0" as *const u8 as *const ::core::ffi::c_char,
                            *SpeName.offset(i as isize),
                        );
                        'port_c_scope_9436: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 5 as ::core::ffi::c_int {
                                fprintf(
                                    fp1,
                                    b"%4d \0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*Spe_Num_Basis.offset(i as isize)).offset(j as isize),
                                );
                                j += 1;
                            }
                        }
                        fprintf(fp1, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    i += 1;
                }
            }
            fprintf(
                fp1,
                b"###                                     ###\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_9047: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_9182: {
                if Print_AtomInfo == 1 as ::core::ffi::c_int {
                    fprintf(
                        fp1,
                        b"%4d %s \0" as *const u8 as *const ::core::ffi::c_char,
                        i,
                        *SpeName.offset(*WhatSpecies.offset(i as isize) as isize),
                    );
                }
                if Print_AtomInfo == 1 as ::core::ffi::c_int {
                    fprintf(
                        fp1,
                        b"(%10.6lf %10.6lf %10.6lf) \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        BohrR
                            * *(*CGlobals::Gxyz.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                        BohrR
                            * *(*CGlobals::Gxyz.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        BohrR
                            * *(*CGlobals::Gxyz.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize),
                    );
                }
                j = 0 as ::core::ffi::c_int;
                if Print_AtomInfo == 1 as ::core::ffi::c_int {
                    fprintf(
                        fp1,
                        b"       (Orbital + Multiple) -> Total\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
                'port_c_scope_9187: {
                    i1 = 0 as ::core::ffi::c_int;
                    while i1 < 4 as ::core::ffi::c_int {
                        'port_c_scope_9191: {
                            'port_c_scope_9192: {
                                i2 = 0 as ::core::ffi::c_int;
                                while i2
                                    < *(*Spe_Num_Basis
                                        .offset(*WhatSpecies.offset(i as isize) as isize))
                                    .offset(i1 as isize)
                                {
                                    'port_c_scope_9196: {
                                        'port_c_scope_9197: {
                                            i3 = 0 as ::core::ffi::c_int;
                                            while i3
                                                < 2 as ::core::ffi::c_int * i1
                                                    + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_9201: {
                                                    *(*ClaOrb.offset(i as isize))
                                                        .offset(j as isize) = i1 * i1 + i3;
                                                    if Print_AtomInfo == 1 as ::core::ffi::c_int {
                                                        fprintf(
                                                            fp1,
                                                            b"      %s ( %d + %d ) ->%4d\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            Name_Angular[i1 as usize][i3 as usize],
                                                            i1 * i1 + i3,
                                                            i2 + 1 as ::core::ffi::c_int,
                                                            j,
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                                i3 += 1;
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
            i += 1;
        }
    }
    if Print_AtomInfo == 1 as ::core::ffi::c_int {
        'port_c_scope_9157: {
            fprintf(
                fp1,
                b"###########################################\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fclose(fp1);
        }
    }
    'port_c_scope_9049: {
        i = 0 as ::core::ffi::c_int;
        while i < SpeciesNum {
            'port_c_scope_9136: {
                free(*SpeName.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SpeName as *mut ::core::ffi::c_void);
    'port_c_scope_9051: {
        i = 0 as ::core::ffi::c_int;
        while i < SpeciesNum {
            'port_c_scope_9106: {
                free(*SpeBasis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SpeBasis as *mut ::core::ffi::c_void);
    'port_c_scope_9053: {
        i = 0 as ::core::ffi::c_int;
        while i < SpeciesNum {
            'port_c_scope_9074: {
                free(*Spe_Num_Basis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Spe_Num_Basis as *mut ::core::ffi::c_void);
    free(WhatSpecies as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn SpeciesString2int(
    mut p: ::core::ffi::c_int,
    mut SpeName: *mut *mut ::core::ffi::c_char,
    mut SpeBasis: *mut *mut ::core::ffi::c_char,
    mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int,
) {
    static mut i: ::core::ffi::c_int = 0;
    static mut l: ::core::ffi::c_int = 0;
    static mut n: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_char = 0;
    let mut cstr: [::core::ffi::c_char; 4] = [0; 4];
    'port_c_scope_8710: {
        l = 0 as ::core::ffi::c_int;
        while l < 5 as ::core::ffi::c_int {
            'port_c_scope_8884: {
                *(*Spe_Num_Basis.offset(p as isize)).offset(l as isize) = 0 as ::core::ffi::c_int;
            }
            l += 1;
        }
    }
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    loop {
        c = *(*SpeBasis.offset(p as isize)).offset(i as isize);
        if !(c as ::core::ffi::c_int != '\0' as i32) {
            break;
        }
        'port_c_scope_8715: {
            if po == 1 as ::core::ffi::c_int {
                'port_c_scope_8741: {
                    if c as ::core::ffi::c_int == 's' as i32 {
                        'port_c_scope_8744: {
                            l = 0 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'p' as i32 {
                        'port_c_scope_8747: {
                            l = 1 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'd' as i32 {
                        'port_c_scope_8750: {
                            l = 2 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'f' as i32 {
                        'port_c_scope_8753: {
                            l = 3 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_8754: {
                            if n == 0 as ::core::ffi::c_int {
                                'port_c_scope_8757: {
                                    cstr[0 as ::core::ffi::c_int as usize] = c;
                                    cstr[1 as ::core::ffi::c_int as usize] =
                                        '\0' as i32 as ::core::ffi::c_char;
                                    *(*Spe_Num_Basis.offset(p as isize)).offset(l as isize) =
                                        atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                    n += 1;
                                }
                            } else {
                                'port_c_scope_8758: {
                                    exit(1 as ::core::ffi::c_int);
                                }
                            }
                        }
                    }
                }
            }
            if *(*SpeBasis.offset(p as isize)).offset(i as isize) as ::core::ffi::c_int
                == '-' as i32
            {
                po = 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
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
        'port_c_scope_8921: {
            'port_c_scope_8926: {
                i = 0 as ::core::ffi::c_int;
                while i <= l1 - 1 as ::core::ffi::c_int {
                    'port_c_scope_8930: {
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::kSpin;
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
    unsafe extern "C" {
        pub(super) static mut fname: [::core::ffi::c_char; 256];
    }
    unsafe extern "C" {
        pub(super) static mut fname_wf: [::core::ffi::c_char; 256];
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
        pub(super) static mut ClaOrb_MAX: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ClaOrb: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut An2Spe: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut OrbName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut OrbSym: [[::core::ffi::c_char; 2]; 5];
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
        pub(super) static mut MulP_theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_dw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MulP_up: ::core::ffi::c_double;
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
        pub(super) static mut l_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut l_min: ::core::ffi::c_int;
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
