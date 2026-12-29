// Original source: source/io_tester.c.
// /*************************************************************
//
//    a simple code for measuring the elapsed time for I/O
//    by Taisuke Ozaki (AIST-RICS), 28. Dec. 2005
//
//    compiling:
//     e.g.
//        gcc -O3 io_tester.c -lm -o io_tester
//
//    usage:
//     ./io_tester
//
//      Then, we will find the elapsed time for writing data to
//      the disk space in your display like this:
//
//      elapased time for I/O    5.83752 (s)
//
// *************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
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
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn rand() -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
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
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const Msize1: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
pub const Msize2: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub const Msize3: ::core::ffi::c_int = 300 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 1000000 as ::core::ffi::c_int;
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut V: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut stime: ::core::ffi::c_double = 0.;
    let mut etime: ::core::ffi::c_double = 0.;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fname: [::core::ffi::c_char; 300] = [0; 300];
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    V = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(Msize1 as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3380: {
        i = 0 as ::core::ffi::c_int;
        while i < Msize1 {
            'port_c_scope_3980: {
                let fresh0 = &raw mut *V.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Msize2 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_3982: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Msize2 {
                        'port_c_scope_3986: {
                            let fresh1 = &raw mut *(*V.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Msize3 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3381: {
        i = 0 as ::core::ffi::c_int;
        while i < Msize1 {
            'port_c_scope_3925: {
                'port_c_scope_3926: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Msize2 {
                        'port_c_scope_3930: {
                            'port_c_scope_3931: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Msize3 {
                                    'port_c_scope_3935: {
                                        *(*(*V.offset(i as isize)).offset(j as isize))
                                            .offset(k as isize) = rnd(1.0f64);
                                    }
                                    k += 1;
                                }
                            }
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    dtime(&raw mut stime);
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"IO_test.txt1\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_3791: {
            'port_c_scope_3799: {
                i = 0 as ::core::ffi::c_int;
                while i < Msize1 {
                    'port_c_scope_3809: {
                        'port_c_scope_3810: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Msize2 {
                                'port_c_scope_3814: {
                                    'port_c_scope_3815: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Msize3 {
                                            'port_c_scope_3833: {
                                                fprintf(
                                                    fp,
                                                    b"%13.3E\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*(*V.offset(i as isize)).offset(j as isize))
                                                        .offset(k as isize),
                                                );
                                                if (k + 1 as ::core::ffi::c_int)
                                                    % 6 as ::core::ffi::c_int
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    fprintf(
                                                        fp,
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                    if Msize3 % 6 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
                                        fprintf(
                                            fp,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_3792: {
            printf(b"could not open a file\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    dtime(&raw mut etime);
    printf(
        b"1.  elapased time for I/O %10.5f (s)\n\0" as *const u8 as *const ::core::ffi::c_char,
        etime - stime,
    );
    dtime(&raw mut stime);
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"IO_test.txt2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_3630: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            'port_c_scope_3639: {
                i = 0 as ::core::ffi::c_int;
                while i < Msize1 {
                    'port_c_scope_3649: {
                        'port_c_scope_3650: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Msize2 {
                                'port_c_scope_3654: {
                                    'port_c_scope_3655: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Msize3 {
                                            'port_c_scope_3675: {
                                                fprintf(
                                                    fp,
                                                    b"%13.3E\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*(*V.offset(i as isize)).offset(j as isize))
                                                        .offset(k as isize),
                                                );
                                                if (k + 1 as ::core::ffi::c_int)
                                                    % 6 as ::core::ffi::c_int
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    fprintf(
                                                        fp,
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                    if Msize3 % 6 as ::core::ffi::c_int != 0 as ::core::ffi::c_int {
                                        fprintf(
                                            fp,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_3631: {
            printf(b"could not open a file\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    dtime(&raw mut etime);
    printf(
        b"2.  elapased time for I/O %10.5f (s)\n\0" as *const u8 as *const ::core::ffi::c_char,
        etime - stime,
    );
    dtime(&raw mut stime);
    sprintf(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"IO_test.txt3\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp != NULL.cast::<FILE>() {
        'port_c_scope_3485: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            'port_c_scope_3495: {
                i = 0 as ::core::ffi::c_int;
                while i < Msize1 {
                    'port_c_scope_3507: {
                        'port_c_scope_3508: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Msize2 {
                                'port_c_scope_3512: {
                                    'port_c_scope_3513: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Msize3 {
                                            'port_c_scope_3517: {
                                                fwrite(
                                                    (*(*V.offset(i as isize)).offset(j as isize))
                                                        .offset(k as isize)
                                                        as *mut ::core::ffi::c_double
                                                        as *const ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_double>()
                                                        as size_t,
                                                    1 as size_t,
                                                    fp,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fclose(fp);
        }
    } else {
        'port_c_scope_3486: {
            printf(b"could not open a file\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    dtime(&raw mut etime);
    printf(
        b"3.  elapased time for I/O %10.5f (s)\n\0" as *const u8 as *const ::core::ffi::c_char,
        etime - stime,
    );
    'port_c_scope_3397: {
        i = 0 as ::core::ffi::c_int;
        while i < Msize1 {
            'port_c_scope_3414: {
                'port_c_scope_3415: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Msize2 {
                        'port_c_scope_3431: {
                            free(*(*V.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*V.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(V as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn rnd(mut width: ::core::ffi::c_double) -> ::core::ffi::c_double {
    let mut result: ::core::ffi::c_double = 0.;
    result = rand() as ::core::ffi::c_double;
    while width < result {
        'port_c_scope_3314: {
            result = result / 2.0f64;
        }
    }
    result = result - width * 0.75f64;
    return result;
}
pub unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    let mut timev: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    gettimeofday(&raw mut timev, NULL);
    *t = timev.tv_sec as ::core::ffi::c_double + timev.tv_usec as ::core::ffi::c_double * 1e-6f64;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval2 {
    pub tv_sec: ::core::ffi::c_long,
    pub tv_usec: ::core::ffi::c_long,
}
