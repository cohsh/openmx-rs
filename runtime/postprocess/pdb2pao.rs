// Original source: source/pdb2pao.c.
// /****************************************************************
//  USAGE:
//
//    ./pdb2pao *.pdb P > *.paoinp
//
//    or
//
//    ./pdb2pao *.pdb O > *.paoinp
//
// ****************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn atof(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn memmove(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
pub const asize3: ::core::ffi::c_int = 20 as ::core::ffi::c_int;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    Set_Names();
    readfile(argv);
    return 0;
}
pub unsafe extern "C" fn readfile(mut argv: *mut *mut ::core::ffi::c_char) {
    static mut po: ::core::ffi::c_int = 0;
    static mut po1: ::core::ffi::c_int = 0;
    static mut num: ::core::ffi::c_int = 0;
    static mut cres: ::core::ffi::c_int = 0;
    static mut rnum: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut num_pao: ::core::ffi::c_int = 0;
    let mut st: [::core::ffi::c_char; 300] = [0; 300];
    let mut buffer: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut buffer0: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut buffer1: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut res: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut res1: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut atom: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut pao: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut x: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut y: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut z: [::core::ffi::c_char; asize1 as usize] = [0; asize1 as usize];
    let mut list_pao: [[::core::ffi::c_char; asize1 as usize]; 100] = [[0; asize1 as usize]; 100];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    fp = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_10304: {
            while fgets(
                &raw mut st as *mut ::core::ffi::c_char,
                300 as ::core::ffi::c_int,
                fp,
            ) != NULL.cast::<::core::ffi::c_char>()
            {
                'port_c_scope_10320: {
                    if strcmp(
                        substr(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            &raw mut st as *mut ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            4 as ::core::ffi::c_int,
                        ),
                        b"ATOM\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_10323: {
                            substr(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                23 as ::core::ffi::c_int,
                                26 as ::core::ffi::c_int,
                            );
                            rnum = atoi(&raw mut buffer as *mut ::core::ffi::c_char);
                        }
                    }
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_10305: {
            printf(b"could not open.\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    num_pao = 0 as ::core::ffi::c_int;
    fp = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_8935: {
            printf(b"<Atoms.SpeciesAndCoordinates\n\0" as *const u8 as *const ::core::ffi::c_char);
            po = 0 as ::core::ffi::c_int;
            num = 0 as ::core::ffi::c_int;
            while fgets(
                &raw mut st as *mut ::core::ffi::c_char,
                300 as ::core::ffi::c_int,
                fp,
            ) != NULL.cast::<::core::ffi::c_char>()
            {
                'port_c_scope_9355: {
                    substr(
                        &raw mut buffer as *mut ::core::ffi::c_char,
                        &raw mut st as *mut ::core::ffi::c_char,
                        0 as ::core::ffi::c_int,
                        4 as ::core::ffi::c_int,
                    );
                    if strcmp(
                        &raw mut buffer as *mut ::core::ffi::c_char,
                        b"END\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_9359: {
                            po = 1 as ::core::ffi::c_int;
                        }
                    } else if strcmp(
                        &raw mut buffer as *mut ::core::ffi::c_char,
                        b"ATOM\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_9362: {
                            num += 1;
                            substr(
                                &raw mut res as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                17 as ::core::ffi::c_int,
                                20 as ::core::ffi::c_int,
                            );
                            substr(
                                &raw mut atom as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                13 as ::core::ffi::c_int,
                                16 as ::core::ffi::c_int,
                            );
                            pdb2pao(
                                &raw mut pao as *mut ::core::ffi::c_char,
                                &raw mut res as *mut ::core::ffi::c_char,
                                &raw mut atom as *mut ::core::ffi::c_char,
                            );
                            substr(
                                &raw mut x as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                31 as ::core::ffi::c_int,
                                38 as ::core::ffi::c_int,
                            );
                            substr(
                                &raw mut y as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                39 as ::core::ffi::c_int,
                                46 as ::core::ffi::c_int,
                            );
                            substr(
                                &raw mut z as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                47 as ::core::ffi::c_int,
                                54 as ::core::ffi::c_int,
                            );
                            substr(
                                &raw mut buffer0 as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                23 as ::core::ffi::c_int,
                                26 as ::core::ffi::c_int,
                            );
                            cres = atoi(&raw mut buffer0 as *mut ::core::ffi::c_char);
                            if cres == 1 as ::core::ffi::c_int
                                && strcmp(
                                    &raw mut atom as *mut ::core::ffi::c_char,
                                    b"H  \0" as *const u8 as *const ::core::ffi::c_char,
                                ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9892: {
                                    strcpy(
                                        &raw mut pao as *mut ::core::ffi::c_char,
                                        b"HNA\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            } else if cres == 1 as ::core::ffi::c_int
                                && strcmp(
                                    &raw mut atom as *mut ::core::ffi::c_char,
                                    b"N  \0" as *const u8 as *const ::core::ffi::c_char,
                                ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9895: {
                                    strcpy(
                                        &raw mut pao as *mut ::core::ffi::c_char,
                                        b"NA\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            } else if cres == rnum
                                && strcmp(
                                    &raw mut atom as *mut ::core::ffi::c_char,
                                    b"O  \0" as *const u8 as *const ::core::ffi::c_char,
                                ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9898: {
                                    strcpy(
                                        &raw mut pao as *mut ::core::ffi::c_char,
                                        b"OC\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            } else if cres == rnum
                                && strcmp(
                                    &raw mut atom as *mut ::core::ffi::c_char,
                                    b"C  \0" as *const u8 as *const ::core::ffi::c_char,
                                ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9901: {
                                    strcpy(
                                        &raw mut pao as *mut ::core::ffi::c_char,
                                        b"CC\0" as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            substr(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                &raw mut pao as *mut ::core::ffi::c_char,
                                0 as ::core::ffi::c_int,
                                1 as ::core::ffi::c_int,
                            );
                            if strcmp(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                b"C\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9447: {
                                    if strcmp(
                                        *argv.offset(2 as ::core::ffi::c_int as isize),
                                        b"P\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut buffer as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            2.0f64,
                                            2.0f64,
                                        );
                                    } else {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut pao as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            2.0f64,
                                            2.0f64,
                                        );
                                    }
                                }
                            } else if strcmp(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                b"N\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9450: {
                                    if strcmp(
                                        *argv.offset(2 as ::core::ffi::c_int as isize),
                                        b"P\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut buffer as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            2.5f64,
                                            2.5f64,
                                        );
                                    } else {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut pao as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            2.5f64,
                                            2.5f64,
                                        );
                                    }
                                }
                            } else if strcmp(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                b"O\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9453: {
                                    if strcmp(
                                        *argv.offset(2 as ::core::ffi::c_int as isize),
                                        b"P\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut buffer as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            3.0f64,
                                            3.0f64,
                                        );
                                    } else {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut pao as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            3.0f64,
                                            3.0f64,
                                        );
                                    }
                                }
                            } else if strcmp(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                b"S\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9456: {
                                    if strcmp(
                                        *argv.offset(2 as ::core::ffi::c_int as isize),
                                        b"P\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut buffer as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            3.0f64,
                                            3.0f64,
                                        );
                                    } else {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut pao as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            3.0f64,
                                            3.0f64,
                                        );
                                    }
                                }
                            } else if strcmp(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                b"H\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_9459: {
                                    if strcmp(
                                        *argv.offset(2 as ::core::ffi::c_int as isize),
                                        b"P\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut buffer as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            0.5f64,
                                            0.5f64,
                                        );
                                    } else {
                                        printf(
                                            b" %4d   %3s  %10.5f  %10.5f  %10.5f    %3.2f %3.2f\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            num,
                                            &raw mut pao as *mut ::core::ffi::c_char,
                                            atof(&raw mut x as *mut ::core::ffi::c_char),
                                            atof(&raw mut y as *mut ::core::ffi::c_char),
                                            atof(&raw mut z as *mut ::core::ffi::c_char),
                                            0.5f64,
                                            0.5f64,
                                        );
                                    }
                                }
                            }
                            i = 0 as ::core::ffi::c_int;
                            po1 = 0 as ::core::ffi::c_int;
                            'port_atomic_readfile_2: loop {
                                'port_c_scope_9404: {
                                    if strcmp(
                                        &raw mut *(&raw mut list_pao
                                            as *mut [::core::ffi::c_char; 100])
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_char,
                                        &raw mut pao as *mut ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_9417: {
                                            po1 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_9418: {
                                            i += 1;
                                        }
                                    }
                                }
                                if !(po1 == 0 as ::core::ffi::c_int && i < num_pao) {
                                    break 'port_atomic_readfile_2;
                                }
                            }
                            if po1 == 0 as ::core::ffi::c_int {
                                'port_c_scope_9380: {
                                    num_pao += 1;
                                    strcpy(
                                        &raw mut *(&raw mut list_pao
                                            as *mut [::core::ffi::c_char; 100])
                                            .offset((num_pao - 1 as ::core::ffi::c_int) as isize)
                                            as *mut ::core::ffi::c_char,
                                        &raw mut pao as *mut ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                    }
                }
            }
            fclose(fp);
            printf(b"Atoms.SpeciesAndCoordinates>\n\0" as *const u8 as *const ::core::ffi::c_char);
            strcpy(
                &raw mut buffer0 as *mut ::core::ffi::c_char,
                b"-s2p1\0" as *const u8 as *const ::core::ffi::c_char,
            );
            strcpy(
                &raw mut buffer1 as *mut ::core::ffi::c_char,
                b"-s2p2d1\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"<Definition.of.Atomic.Species\n\0" as *const u8 as *const ::core::ffi::c_char);
            'port_c_scope_8955: {
                i = 0 as ::core::ffi::c_int;
                while i < num_pao {
                    'port_c_scope_9257: {
                        substr(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                        );
                        if strcmp(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            b"H\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_9261: {
                                printf(
                                    b"   %3s  %3s%5s     H_TM\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut buffer0 as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_8956: {
                i = 0 as ::core::ffi::c_int;
                while i < num_pao {
                    'port_c_scope_9198: {
                        substr(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                        );
                        if strcmp(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            b"C\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_9202: {
                                printf(
                                    b"   %3s  %3s%7s    C_TM_PCC\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut buffer1 as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_8957: {
                i = 0 as ::core::ffi::c_int;
                while i < num_pao {
                    'port_c_scope_9139: {
                        substr(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                        );
                        if strcmp(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            b"N\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_9143: {
                                printf(
                                    b"   %3s  %3s%7s    N_TM_PCC\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut buffer1 as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_8958: {
                i = 0 as ::core::ffi::c_int;
                while i < num_pao {
                    'port_c_scope_9080: {
                        substr(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                        );
                        if strcmp(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            b"O\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_9084: {
                                printf(
                                    b"   %3s  %3s%7s    O_TM_PCC\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut buffer1 as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_8959: {
                i = 0 as ::core::ffi::c_int;
                while i < num_pao {
                    'port_c_scope_8970: {
                        substr(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            1 as ::core::ffi::c_int,
                        );
                        if strcmp(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            b"S\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_8974: {
                                printf(
                                    b"   %3s  %3s%7s    S_TM_PCC\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut *(&raw mut list_pao as *mut [::core::ffi::c_char; 100])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_char,
                                    &raw mut buffer1 as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            printf(b"Definition.of.Atomic.Species>\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    } else {
        'port_c_scope_8936: {
            printf(b"could not open.\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    };
}
pub unsafe extern "C" fn pdb2pao(
    mut pao: *mut ::core::ffi::c_char,
    mut res: *mut ::core::ffi::c_char,
    mut atom: *mut ::core::ffi::c_char,
) {
    static mut po: ::core::ffi::c_int = 0;
    static mut i: ::core::ffi::c_int = 0;
    static mut ir: ::core::ffi::c_int = 0;
    static mut ia: ::core::ffi::c_int = 0;
    po = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    'port_atomic_pdb2pao_0: loop {
        'port_c_scope_10153: {
            if strcmp(
                res as *const ::core::ffi::c_char,
                &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
                    .offset(i as isize) as *mut ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                'port_c_scope_10166: {
                    po = 1 as ::core::ffi::c_int;
                    ir = i;
                }
            } else {
                'port_c_scope_10167: {
                    i += 1;
                }
            }
        }
        if !(po == 0 as ::core::ffi::c_int && i < asize3) {
            break 'port_atomic_pdb2pao_0;
        }
    }
    po = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    'port_atomic_pdb2pao_1: loop {
        'port_c_scope_10093: {
            if strcmp(
                atom as *const ::core::ffi::c_char,
                &raw mut *(&raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
                    as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
                    .offset(ir as isize)
                    as *mut [[::core::ffi::c_char; 100]; 2])
                    .offset(i as isize)
                    as *mut [::core::ffi::c_char; 100])
                    .offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                'port_c_scope_10111: {
                    po = 1 as ::core::ffi::c_int;
                    ia = i;
                }
            } else {
                'port_c_scope_10112: {
                    i += 1;
                }
            }
        }
        if !(po == 0 as ::core::ffi::c_int && i < CGlobals::Num_Atoms[ir as usize]) {
            break 'port_atomic_pdb2pao_1;
        }
    }
    strcpy(
        pao as *mut ::core::ffi::c_char,
        &raw mut *(&raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(ir as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(i as isize) as *mut [::core::ffi::c_char; 100])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
    );
}
pub unsafe extern "C" fn substr(
    mut buffer: *mut ::core::ffi::c_char,
    mut string: *const ::core::ffi::c_char,
    mut nStart: ::core::ffi::c_int,
    mut nStop: ::core::ffi::c_int,
) -> *mut ::core::ffi::c_char {
    memmove(
        buffer as *mut ::core::ffi::c_void,
        string.offset(nStart as isize) as *const ::core::ffi::c_void,
        (nStop - nStart) as size_t,
    );
    *buffer.offset((nStop - nStart) as isize) = '\0' as i32 as ::core::ffi::c_char;
    return buffer;
}
pub unsafe extern "C" fn Set_Names() {
    CGlobals::Num_Atoms[0 as ::core::ffi::c_int as usize] = 7 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"GLY\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(0 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[1 as ::core::ffi::c_int as usize] = 9 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"ALA\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(1 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[2 as ::core::ffi::c_int as usize] = 13 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"VAL\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(2 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[3 as ::core::ffi::c_int as usize] = 15 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"LEU\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(3 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[4 as ::core::ffi::c_int as usize] = 15 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"ILE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(4 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[5 as ::core::ffi::c_int as usize] = 13 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"PRO\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(5 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[6 as ::core::ffi::c_int as usize] = 21 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(6 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"PHE\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CZ \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(15 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(16 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(17 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(18 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(19 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HZ \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(6 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(20 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[7 as ::core::ffi::c_int as usize] = 14 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(7 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"MET\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CS2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CS1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"SD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"S2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(7 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[8 as ::core::ffi::c_int as usize] = 24 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"TRP\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CW1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CW2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CZ2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CZ3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CH2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"NE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"NW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(15 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(16 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(17 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(18 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HNW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(19 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(20 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HZ2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(21 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HZ3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(22 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HH2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(8 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(23 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[9 as ::core::ffi::c_int as usize] = 20 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(9 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"CYS\0" as *const u8 as *const ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[10 as ::core::ffi::c_int as usize] = 17 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(10 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"LYS\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"NZ \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"NA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(15 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HZ \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HNA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(10 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(16 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[11 as ::core::ffi::c_int as usize] = 20 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(11 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"ARG\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CZ \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"NE \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"NH1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"NR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"NH2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"NR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(15 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(16 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(17 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HH1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(18 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HH2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(11 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(19 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[12 as ::core::ffi::c_int as usize] = 20 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(12 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"HIS\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CH2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CW1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CH1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CH1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"ND1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"NW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"NE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"NW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(15 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HNW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(16 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(17 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(18 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HNW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(12 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(19 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[13 as ::core::ffi::c_int as usize] = 12 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(13 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"ASP\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(13 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[14 as ::core::ffi::c_int as usize] = 14 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(14 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"GLU\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(14 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[15 as ::core::ffi::c_int as usize] = 13 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(15 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"ASN\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"ND2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(15 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[16 as ::core::ffi::c_int as usize] = 15 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(16 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"GLN\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"NE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(16 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[17 as ::core::ffi::c_int as usize] = 11 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(17 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"SER\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(17 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[18 as ::core::ffi::c_int as usize] = 13 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(18 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"THR\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"COH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OG1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HG2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(18 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    CGlobals::Num_Atoms[19 as ::core::ffi::c_int as usize] = 21 as ::core::ffi::c_int;
    strcpy(
        &raw mut *(&raw mut CGlobals::Name_Residues as *mut [::core::ffi::c_char; 100])
            .offset(19 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"TYR\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(0 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(1 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"C  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(2 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"C2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(3 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CG \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(4 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(5 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(6 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(7 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CB2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(8 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"CZ \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"CY\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(9 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"N  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(10 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"O  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(11 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OH \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(12 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HA \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(13 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"H  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HN\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(14 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HB \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"H2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(15 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(16 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HD2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(17 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(18 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HE2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(19 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"HH \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"HO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
    strcpy2(
        &raw mut *(&raw mut *(&raw mut CGlobals::NameAtoms
            as *mut [[[::core::ffi::c_char; 100]; 2]; 100])
            .offset(19 as ::core::ffi::c_int as isize)
            as *mut [[::core::ffi::c_char; 100]; 2])
            .offset(20 as ::core::ffi::c_int as isize) as *mut [::core::ffi::c_char; 100],
        b"OXT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"OC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    );
}
pub unsafe extern "C" fn strcpy2(
    mut names: *mut [::core::ffi::c_char; asize2 as usize],
    mut pdb: *mut ::core::ffi::c_char,
    mut pao: *mut ::core::ffi::c_char,
) {
    strcpy(
        &raw mut *names.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        pdb as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *names.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        pao as *const ::core::ffi::c_char,
    );
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    pub static mut Name_Residues: [[::core::ffi::c_char; super::asize2 as usize];
        super::asize1 as usize] = [[0; super::asize2 as usize]; super::asize1 as usize];
    pub static mut NameAtoms: [[[[::core::ffi::c_char; super::asize2 as usize]; 2];
        super::asize1 as usize]; 30] =
        [[[[0; super::asize2 as usize]; 2]; super::asize1 as usize]; 30];
    pub static mut Num_Atoms: [::core::ffi::c_int; super::asize1 as usize] =
        [0; super::asize1 as usize];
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

pub const asize1: ::core::ffi::c_int = 100;

pub const asize2: ::core::ffi::c_int = 100;
