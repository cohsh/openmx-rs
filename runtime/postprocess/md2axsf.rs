// Original source: source/md2axsf.c.
// /**********************************************************************
//   md2axsf.c:
//
//      md2axsf.c is a routine to convert a md file to a axsf file.
//      This code follows GNU-GPL.
//
//      Compile: gcc md2axsf.c -lm -o md2axsf
//
//      usage:  ./md2axsf input.md output.axsf
//
//   Log of md2axsf.c:
//
//      March/15/2016  Released by T. Ozaki
//      October/02/2020  Modified by N. Yamaguchi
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
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strncmp(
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const strsize: ::core::ffi::c_int = 600 as ::core::ffi::c_int;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ns: ::core::ffi::c_int = 0;
    let mut na: ::core::ffi::c_int = 0;
    let mut nline: ::core::ffi::c_int = 0;
    let mut atomnum: ::core::ffi::c_int = 0;
    let mut numsnapshot: ::core::ffi::c_int = 0;
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp0: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut read_str: [::core::ffi::c_char; strsize as usize] = [0; strsize as usize];
    let mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    Set_Atom_Symbol();
    fp1 = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_5207: {
            nline = 0 as ::core::ffi::c_int;
            while fgets(read_str.as_mut_ptr(), strsize, fp1) != NULL.cast() {
                'port_c_scope_5229: {
                    nline += 1;
                }
            }
            fclose(fp1);
        }
    } else {
        'port_c_scope_5208: {
            printf(
                b"could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    fp1 = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_5159: {
            fscanf(
                fp1,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut atomnum,
            );
            fclose(fp1);
        }
    } else {
        'port_c_scope_5160: {
            printf(
                b"could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    numsnapshot = nline / (atomnum + 2 as ::core::ffi::c_int);
    fp0 = fopen(
        *argv.offset(2 as ::core::ffi::c_int as isize),
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp0 != NULL.cast() {
        'port_c_scope_4566: {
            fprintf(
                fp0,
                b"ANIMSTEPS %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                numsnapshot,
            );
            fprintf(
                fp0,
                b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fp1 = fopen(
                *argv.offset(1 as ::core::ffi::c_int as isize),
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp1 != NULL.cast() {
                'port_c_scope_4593: {
                    'port_c_scope_4606: {
                        ns = 1 as ::core::ffi::c_int;
                        while ns <= numsnapshot {
                            'port_c_scope_4617: {
                                loop {
                                    'port_c_scope_5064: {
                                        fscanf(
                                            fp1,
                                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                            &raw mut read_str as *mut ::core::ffi::c_char,
                                        );
                                    }
                                    if !(strcmp(
                                        &raw mut read_str as *mut ::core::ffi::c_char,
                                        b"Cell_Vectors=\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    ) != 0)
                                    {
                                        break;
                                    }
                                }
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fprintf(
                                    fp0,
                                    b"PRIMVEC %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    ns,
                                );
                                'port_c_scope_4629: {
                                    i = 1 as ::core::ffi::c_int;
                                    while i <= 3 as ::core::ffi::c_int {
                                        'port_c_scope_4867: {
                                            'port_c_scope_4868: {
                                                j = 1 as ::core::ffi::c_int;
                                                while j <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_4880: {
                                                        fprintf(
                                                            fp0,
                                                            b" %15.7f \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            tv[i as usize][j as usize],
                                                        );
                                                    }
                                                    j += 1;
                                                }
                                            }
                                            fprintf(
                                                fp0,
                                                b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                                fprintf(
                                    fp0,
                                    b"PRIMCOORD %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    ns,
                                );
                                fprintf(
                                    fp0,
                                    b"  %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    atomnum,
                                    1 as ::core::ffi::c_int,
                                );
                                'port_c_scope_4632: {
                                    na = 1 as ::core::ffi::c_int;
                                    while na <= atomnum {
                                        'port_c_scope_4636: {
                                            fscanf(
                                                fp1,
                                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut read_str as *mut ::core::ffi::c_char,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut x,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut y,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut z,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fscanf(
                                                fp1,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut tmp,
                                            );
                                            fprintf(
                                                fp0,
                                                b"  %3d \0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                Atomic_Number(
                                                    &raw mut read_str as *mut ::core::ffi::c_char,
                                                ),
                                            );
                                            fprintf(
                                                fp0,
                                                b"%15.7f\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                x,
                                            );
                                            fprintf(
                                                fp0,
                                                b"%15.7f\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                y,
                                            );
                                            fprintf(
                                                fp0,
                                                b"%15.7f\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                z,
                                            );
                                        }
                                        na += 1;
                                    }
                                }
                            }
                            ns += 1;
                        }
                    }
                    fclose(fp1);
                }
            } else {
                'port_c_scope_4594: {
                    printf(
                        b"could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        *argv.offset(1 as ::core::ffi::c_int as isize),
                    );
                }
            }
            fclose(fp0);
        }
    } else {
        'port_c_scope_4567: {
            printf(
                b"could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(2 as ::core::ffi::c_int as isize),
            );
        }
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn Atomic_Number(
    mut species: *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_4505: {
            if strncmp(
                species as *const ::core::ffi::c_char,
                &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
                    .offset(i as isize) as *mut ::core::ffi::c_char,
                4 as size_t,
            ) == 0 as ::core::ffi::c_int
            {
                po = 1 as ::core::ffi::c_int;
            } else {
                i += 1;
            }
        }
        if !(po == 0 as ::core::ffi::c_int && i < 104 as ::core::ffi::c_int) {
            break;
        }
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn Set_Atom_Symbol() {
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"E\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"H\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"He\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Li\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Be\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"B\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(6 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(7 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(9 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"F\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(10 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ne\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(11 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Na\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(12 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Mg\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(13 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Al\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(14 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Si\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(15 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(16 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(17 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cl\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(18 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ar\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(19 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"K\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(20 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ca\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(21 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sc\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(22 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ti\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(23 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"V\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(24 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(25 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Mn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(26 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Fe\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(27 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Co\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(28 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ni\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(29 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(30 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Zn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(31 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ga\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(32 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ge\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(33 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"As\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(34 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Se\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(35 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Br\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(36 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Kr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(37 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Rb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(38 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(39 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Y\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(40 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Zr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(41 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Nb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(42 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Mo\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(43 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tc\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(44 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ru\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(45 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Rh\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(46 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(47 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ag\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(48 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(49 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"In\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(50 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(51 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(52 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Te\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(53 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"I\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(54 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Xe\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(55 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cs\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(56 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ba\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(57 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"La\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(58 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ce\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(59 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(60 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Nd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(61 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(62 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(63 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Eu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(64 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Gd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(65 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(66 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Dy\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(67 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ho\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(68 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Er\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(69 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(70 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Yb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(71 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Lu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(72 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Hf\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(73 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ta\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(74 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"W\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(75 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Re\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(76 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(77 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ir\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(78 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pt\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(79 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Au\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(80 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Hg\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(81 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tl\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(82 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(83 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Bi\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(84 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Po\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(85 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"At\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(86 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Rn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(87 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Fr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(88 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ra\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(89 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ac\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(90 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Th\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(91 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(92 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(93 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Np\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(94 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(95 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Am\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(96 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(97 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Bk\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(98 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cf\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(99 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Es\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(100 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Fm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(101 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Md\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(102 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"No\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(103 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Lr\0" as *const u8 as *const ::core::ffi::c_char,
    );
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    #[no_mangle]
    pub static mut Atom_Symbol: [[::core::ffi::c_char; 4]; 105] = [[0; 4]; 105];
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
