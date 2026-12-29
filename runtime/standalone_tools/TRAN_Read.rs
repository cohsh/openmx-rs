// Original source: source/TRAN_Read.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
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
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
pub const LEN: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub unsafe extern "C" fn TRAN_Read_double(
    mut str: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut a: *mut ::core::ffi::c_double,
) {
    macro_rules! a_ref {
        ($i:expr, $j:expr) => {
            *a.offset((n1 * ($j - 1 as ::core::ffi::c_int) + $i - 1 as ::core::ffi::c_int) as isize)
        };
    }

    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut d1: ::core::ffi::c_int = 0;
    let mut d2: ::core::ffi::c_int = 0;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; LEN as usize] = [0; LEN as usize];
    fp = fopen(str, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp == NULL.cast::<FILE>() {
        'port_c_scope_7897: {
            printf(
                b"cannot open %s and continue\n\0" as *const u8 as *const ::core::ffi::c_char,
                str,
            );
            return;
        }
    }
    printf(
        b"TRAN_Read_double> Read data from flle=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        str,
    );
    fgets(&raw mut buf as *mut ::core::ffi::c_char, LEN, fp);
    sscanf(
        &raw mut buf as *mut ::core::ffi::c_char,
        b"%d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut m1,
        &raw mut m2,
        &raw mut d1,
        &raw mut d2,
    );
    m1 = (n1 == 0 || m2 != n2) as ::core::ffi::c_int;
    if m1 != 0 {
        printf(
            b"\n\nERROR, size is different, %s , %d %d %d %d\n\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
            str,
            n1,
            n2,
            m1,
            m2,
        );
    } else {
        'port_c_scope_7721: {
            i = 0 as ::core::ffi::c_int;
            while i < n1 * n2 {
                'port_c_scope_7808: {
                    *a.offset(i as isize) = 0.0f64;
                }
                i += 1;
            }
        }
        while fgets(&raw mut buf as *mut ::core::ffi::c_char, LEN, fp)
            != NULL.cast::<::core::ffi::c_char>()
        {
            if sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%d %d %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut i,
                &raw mut j,
                &raw mut x1,
                &raw mut x2,
            ) == 0 as ::core::ffi::c_int
            {
                break;
            }
            a_ref!(i, j) = x1;
        }
    }
    fclose(fp);
}
pub unsafe extern "C" fn TRAN_Read_dcomplex(
    mut str: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut a: *mut dcomplex,
) {
    macro_rules! a_ref {
        ($i:expr, $j:expr) => {
            *a.offset((n1 * ($j - 1 as ::core::ffi::c_int) + $i - 1 as ::core::ffi::c_int) as isize)
        };
    }

    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut m1: ::core::ffi::c_int = 0;
    let mut m2: ::core::ffi::c_int = 0;
    let mut d1: ::core::ffi::c_int = 0;
    let mut d2: ::core::ffi::c_int = 0;
    let mut x1: ::core::ffi::c_double = 0.;
    let mut x2: ::core::ffi::c_double = 0.;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; LEN as usize] = [0; LEN as usize];
    fp = fopen(str, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp == NULL.cast::<FILE>() {
        'port_c_scope_8141: {
            printf(
                b"cannot open %s and continue\n\0" as *const u8 as *const ::core::ffi::c_char,
                str,
            );
            return;
        }
    }
    printf(
        b"TRAN_Read_dcomplex> Read data from flle=%s\n\0" as *const u8
            as *const ::core::ffi::c_char,
        str,
    );
    fgets(&raw mut buf as *mut ::core::ffi::c_char, LEN, fp);
    sscanf(
        &raw mut buf as *mut ::core::ffi::c_char,
        b"%d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut m1,
        &raw mut m2,
        &raw mut d1,
        &raw mut d2,
    );
    m1 = (n1 == 0 || m2 != n2) as ::core::ffi::c_int;
    if m1 != 0 {
        printf(
            b"\n\nERROR, size is different, %s , %d %d %d %d\n\n\n\0" as *const u8
                as *const ::core::ffi::c_char,
            str,
            n1,
            n2,
            m1,
            m2,
        );
    } else {
        'port_c_scope_7941: {
            i = 0 as ::core::ffi::c_int;
            while i < n1 * n2 {
                'port_c_scope_8045: {
                    (*a.offset(i as isize)).r = 0.0f64;
                    (*a.offset(i as isize)).i = 0.0f64;
                }
                i += 1;
            }
        }
        while fgets(&raw mut buf as *mut ::core::ffi::c_char, LEN, fp)
            != NULL.cast::<::core::ffi::c_char>()
        {
            if sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%d %d %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut i,
                &raw mut j,
                &raw mut x1,
                &raw mut x2,
            ) == 0 as ::core::ffi::c_int
            {
                break;
            }
            a_ref!(i, j).r = x1;
            a_ref!(i, j).i = x2;
        }
    }
    fclose(fp);
}
pub unsafe extern "C" fn TRAN_FRead2_binary_double(
    mut fp: *mut FILE,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut gc: *mut ::core::ffi::c_double,
) {
    macro_rules! gc_ref {
        ($i:expr, $j:expr) => {
            *gc.offset((n1 * $j + $i) as isize)
        };
    }

    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut v: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iv: [::core::ffi::c_int; 10] = [0; 10];
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    printf(
        b"n=%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        n1,
        n2,
    );
    v = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n1 as size_t),
    ) as *mut ::core::ffi::c_double;
    fread(
        &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        2 as size_t,
        fp,
    );
    i1 = iv[0 as ::core::ffi::c_int as usize];
    i2 = iv[1 as ::core::ffi::c_int as usize];
    if i1 != n1 || i2 != n2 {
        'port_c_scope_8356: {
            printf(
                b" i1!=n1 || i2!=n2,  i1=%d i2=%d n1=%d n2=%d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                i1,
                i2,
                n1,
                n2,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    'port_c_scope_8182: {
        i = 0 as ::core::ffi::c_int;
        while i < n1 * n2 {
            *gc.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    'port_c_scope_8183: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_8196: {
                fread(
                    &raw mut iv as *mut ::core::ffi::c_int as *mut ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    3 as size_t,
                    fp,
                );
                if iv[0 as ::core::ffi::c_int as usize] != j {
                    'port_c_scope_8286: {
                        printf(
                            b"data format error j=%d iv[0]=%d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            j,
                            iv[0 as ::core::ffi::c_int as usize],
                        );
                        exit(0 as ::core::ffi::c_int);
                    }
                }
                i1 = iv[1 as ::core::ffi::c_int as usize];
                i2 = iv[2 as ::core::ffi::c_int as usize];
                if i1 <= i2 {
                    'port_c_scope_8203: {
                        fread(
                            v as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            (i2 - i1 + 1 as ::core::ffi::c_int) as size_t,
                            fp,
                        );
                        'port_c_scope_8205: {
                            i = i1;
                            while i <= i2 {
                                'port_c_scope_8209: {
                                    gc_ref!(i, j) = *v.offset((i - i1) as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
            }
            j += 1;
        }
    }
    free(v as *mut ::core::ffi::c_void);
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

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
