// Original source: source/TRAN_Print.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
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
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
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

#[no_mangle]
pub unsafe extern "C" fn TRAN_Print2_set_eps(mut e1: ::core::ffi::c_double) {
    CGlobals::eps = e1;
    printf(
        b"TRAN_Print2 eps changed , eps=%le\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::eps,
    );
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print2_set_max(mut m1: ::core::ffi::c_int) {
    CGlobals::max = m1;
    printf(
        b"TRAN_Print2 max changed , max=%i\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::max,
    );
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print2_dcomplex(
    mut name: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut gc: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut total: ::core::ffi::c_int = 0;
    total = 0 as ::core::ffi::c_int;
    printf(
        b"TRAN_Print2_dcomplex <%s> n=%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        n1,
        n2,
    );
    'port_c_scope_8605: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_8609: {
                'port_c_scope_8610: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n1 {
                        'port_c_scope_8614: {
                            if fabs((*gc.offset((n1 * j + i) as isize)).r) > CGlobals::eps
                                || fabs((*gc.offset((n1 * j + i) as isize)).i) > CGlobals::eps
                            {
                                'port_c_scope_8617: {
                                    printf(
                                        b"%d %d (%le %le)\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i,
                                        j,
                                        (*gc.offset((n1 * j + i) as isize)).r,
                                        (*gc.offset((n1 * j + i) as isize)).i,
                                    );
                                    total += 1;
                                    if total > CGlobals::max {
                                        'port_c_scope_8622: {
                                            printf(
                                                b"# of print >max\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print2_double(
    mut name: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut gc: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut total: ::core::ffi::c_int = 0;
    total = 0 as ::core::ffi::c_int;
    printf(
        b"TRAN_Print2_double <%s> n=%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        n1,
        n2,
    );
    'port_c_scope_8761: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_8765: {
                'port_c_scope_8766: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n1 {
                        'port_c_scope_8770: {
                            if fabs(*gc.offset((n1 * j + i) as isize)) > CGlobals::eps {
                                'port_c_scope_8773: {
                                    printf(
                                        b"%d %d %d %le\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i,
                                        j,
                                        n1 * j + i,
                                        *gc.offset((n1 * j + i) as isize),
                                    );
                                    total += 1;
                                    if total > CGlobals::max {
                                        'port_c_scope_8778: {
                                            printf(
                                                b"# of print >max\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print2_dx_dcomplex(
    mut name: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut dx1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut dx2: ::core::ffi::c_int,
    mut gc: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut total: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    printf(
        b"TRAN_Print2_dcomplex <%s> n=%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        n1,
        n2,
    );
    'port_c_scope_8890: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_8894: {
                'port_c_scope_8895: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n1 {
                        'port_c_scope_8899: {
                            if fabs((*gc.offset((n1 * j + i) as isize)).r) > CGlobals::eps
                                || fabs((*gc.offset((n1 * j + i) as isize)).i) > CGlobals::eps
                            {
                                'port_c_scope_8902: {
                                    printf(
                                        b"%d %d (%le %le)\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i,
                                        j,
                                        (*gc.offset((n1 * j + i) as isize)).r,
                                        (*gc.offset((n1 * j + i) as isize)).i,
                                    );
                                    total += 1;
                                    if total > CGlobals::max {
                                        'port_c_scope_8907: {
                                            printf(
                                                b"# of print >max\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        i += dx1;
                    }
                }
            }
            j += dx2;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print2_dx_double(
    mut name: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut dx1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut dx2: ::core::ffi::c_int,
    mut gc: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut total: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    printf(
        b"TRAN_Print2_double <%s> n=%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        n1,
        n2,
    );
    'port_c_scope_9047: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_9051: {
                'port_c_scope_9052: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n1 {
                        'port_c_scope_9056: {
                            if fabs(*gc.offset((n1 * j + i) as isize)) > CGlobals::eps {
                                'port_c_scope_9059: {
                                    printf(
                                        b"%d %d %le\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        i,
                                        j,
                                        *gc.offset((n1 * j + i) as isize),
                                    );
                                    total += 1;
                                    if total > CGlobals::max {
                                        'port_c_scope_9064: {
                                            printf(
                                                b"# of print >max\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        i += dx1;
                    }
                }
            }
            j += dx2;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_FPrint2_double(
    mut name: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut gc: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut total: ::core::ffi::c_int = 0;
    static mut max: ::core::ffi::c_int = 10000 as ::core::ffi::c_int;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    total = 0 as ::core::ffi::c_int;
    fp = fopen(name, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_9289: {
            printf(
                b"can not open %s\nexit\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
            );
            return;
        }
    }
    fprintf(
        fp,
        b"TRAN_FPrint2_double <%s> n=%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        n1,
        n2,
    );
    'port_c_scope_9169: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_9181: {
                'port_c_scope_9182: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n1 {
                        'port_c_scope_9186: {
                            if fabs(*gc.offset((n1 * j + i) as isize)) > CGlobals::eps {
                                'port_c_scope_9189: {
                                    fprintf(
                                        fp,
                                        b"%d %d %le\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        i,
                                        j,
                                        *gc.offset((n1 * j + i) as isize),
                                    );
                                    total += 1;
                                    if total > max {
                                        'port_c_scope_9194: {
                                            fprintf(
                                                fp,
                                                b"# of print >max\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            return;
                                        }
                                    }
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_FPrint2_dcomplex(
    mut name: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut gc: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut total: ::core::ffi::c_int = 0;
    static mut eps: ::core::ffi::c_double = 1.0e-30f64;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    total = 0 as ::core::ffi::c_int;
    fp = fopen(name, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_9474: {
            printf(
                b"can not open %s\nexit\n\0" as *const u8 as *const ::core::ffi::c_char,
                name,
            );
            return;
        }
    }
    fprintf(
        fp,
        b"TRAN_FPrint2_double <%s> n=%d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        name,
        n1,
        n2,
    );
    'port_c_scope_9334: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_9345: {
                'port_c_scope_9346: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n1 {
                        'port_c_scope_9350: {
                            if fabs((*gc.offset((n1 * j + i) as isize)).r) > eps
                                || fabs((*gc.offset((n1 * j + i) as isize)).i) > eps
                            {
                                'port_c_scope_9353: {
                                    fprintf(
                                        fp,
                                        b"%d %d %30.15lf %30.15lf\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        i,
                                        j,
                                        (*gc.offset((n1 * j + i) as isize)).r,
                                        (*gc.offset((n1 * j + i) as isize)).i,
                                    );
                                    total += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            j += 1;
        }
    }
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_FPrint2_binary_double(
    mut fp: *mut FILE,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut gc: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut total: ::core::ffi::c_int = 0;
    static mut eps: ::core::ffi::c_double = 1.0e-12f64;
    let mut v: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut iv: [::core::ffi::c_int; 10] = [0; 10];
    let mut i0: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    v = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n1 as size_t),
    ) as *mut ::core::ffi::c_double;
    i = 0 as ::core::ffi::c_int;
    let fresh0 = i;
    i = i + 1;
    iv[fresh0 as usize] = n1;
    let fresh1 = i;
    i = i + 1;
    iv[fresh1 as usize] = n2;
    fwrite(
        &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        2 as size_t,
        fp,
    );
    'port_c_scope_9521: {
        j = 0 as ::core::ffi::c_int;
        while j < n2 {
            'port_c_scope_9534: {
                i0 = 0 as ::core::ffi::c_int;
                i1 = -(1 as ::core::ffi::c_int);
                'port_c_scope_9537: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n1 {
                        if fabs(*gc.offset((n1 * j + i) as isize)) > eps {
                            i0 = i;
                            break;
                        } else {
                            i += 1;
                        }
                    }
                }
                'port_c_scope_9538: {
                    i = n1 - 1 as ::core::ffi::c_int;
                    while i >= 0 as ::core::ffi::c_int {
                        if fabs(*gc.offset((n1 * j + i) as isize)) > eps {
                            i1 = i;
                            break;
                        } else {
                            i -= 1;
                        }
                    }
                }
                count = 0 as ::core::ffi::c_int;
                let fresh2 = count;
                count = count + 1;
                iv[fresh2 as usize] = j;
                let fresh3 = count;
                count = count + 1;
                iv[fresh3 as usize] = i0;
                let fresh4 = count;
                count = count + 1;
                iv[fresh4 as usize] = i1;
                fwrite(
                    &raw mut iv as *mut ::core::ffi::c_int as *const ::core::ffi::c_void,
                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                    count as size_t,
                    fp,
                );
                if i0 <= i1 {
                    'port_c_scope_9546: {
                        'port_c_scope_9547: {
                            i = i0;
                            while i <= i1 {
                                'port_c_scope_9572: {
                                    *v.offset((i - i0) as isize) =
                                        *gc.offset((n1 * j + i) as isize);
                                }
                                i += 1;
                            }
                        }
                        fwrite(
                            v as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            (i1 - i0 + 1 as ::core::ffi::c_int) as size_t,
                            fp,
                        );
                    }
                }
            }
            j += 1;
        }
    }
    free(v as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    pub(super) static mut eps: ::core::ffi::c_double = 1.0e-7f64;
    pub(super) static mut max: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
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
