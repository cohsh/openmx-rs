// Original source: source/rmmpi.c.
#![allow(clippy::missing_safety_doc, suspicious_runtime_symbol_definitions)]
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
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn system(__command: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn strcmp(_: *const ::core::ffi::c_char, _: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn memmove(
        _: *mut ::core::ffi::c_void,
        _: *const ::core::ffi::c_void,
        _: ::core::ffi::c_ulong,
    ) -> *mut ::core::ffi::c_void;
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
pub unsafe fn main() -> ::core::ffi::c_int {
    static mut pid: ::core::ffi::c_int = 0;
    static mut st: [::core::ffi::c_char; 300] = [0; 300];
    static mut buffer: [::core::ffi::c_char; 800] = [0; 800];
    static mut operate: [::core::ffi::c_char; 800] = [0; 800];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    sprintf(
        &raw mut operate as *mut ::core::ffi::c_char,
        b"ps aux > rmmpi_tmp\0" as *const u8 as *const ::core::ffi::c_char,
    );
    system(&raw mut operate as *mut ::core::ffi::c_char);
    fp = fopen(
        b"rmmpi_tmp\0" as *const u8 as *const ::core::ffi::c_char,
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_1994: {
            while fgets(
                &raw mut st as *mut ::core::ffi::c_char,
                300 as ::core::ffi::c_int,
                fp,
            ) != NULL.cast::<::core::ffi::c_char>()
            {
                'port_c_scope_2014: {
                    if strcmp(
                        substr(
                            &raw mut buffer as *mut ::core::ffi::c_char,
                            &raw mut st as *mut ::core::ffi::c_char,
                            0 as ::core::ffi::c_int,
                            5 as ::core::ffi::c_int,
                        ),
                        b"ozaki\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_2017: {
                            substr(
                                &raw mut buffer as *mut ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                                6 as ::core::ffi::c_int,
                                16 as ::core::ffi::c_int,
                            );
                            pid = atoi(&raw mut buffer as *mut ::core::ffi::c_char);
                            printf(
                                b"%s %2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                substr(
                                    &raw mut buffer as *mut ::core::ffi::c_char,
                                    &raw mut st as *mut ::core::ffi::c_char,
                                    0 as ::core::ffi::c_int,
                                    5 as ::core::ffi::c_int,
                                ),
                                pid,
                            );
                            sprintf(
                                &raw mut operate as *mut ::core::ffi::c_char,
                                b"kill -9 %2d\0" as *const u8 as *const ::core::ffi::c_char,
                                pid,
                            );
                            system(&raw mut operate as *mut ::core::ffi::c_char);
                        }
                    }
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_1995: {
            printf(b"could not open.\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    sprintf(
        &raw mut operate as *mut ::core::ffi::c_char,
        b"rm rmmpi_tmp\0" as *const u8 as *const ::core::ffi::c_char,
    );
    system(&raw mut operate as *mut ::core::ffi::c_char);
    return 0;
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
        (nStop - nStart) as ::core::ffi::c_ulong,
    );
    *buffer.offset((nStop - nStart) as isize) = '\0' as i32 as ::core::ffi::c_char;
    return buffer;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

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
