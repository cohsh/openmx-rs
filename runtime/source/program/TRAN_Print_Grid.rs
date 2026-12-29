// Original source: source/TRAN_Print_Grid.c.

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
pub unsafe extern "C" fn TRAN_Print_Grid_Cell1(
    mut filename: *mut ::core::ffi::c_char,
    mut n1: ::core::ffi::c_int,
    mut n2: ::core::ffi::c_int,
    mut n3: ::core::ffi::c_int,
    mut My_Cell1: *mut ::core::ffi::c_int,
    mut realgrid: *mut ::core::ffi::c_double,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut MN: ::core::ffi::c_int = 0;
    let mut val: ::core::ffi::c_double = 0.;
    static mut eps: ::core::ffi::c_double = 1.0e-7f64;
    fp = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    'port_c_scope_8944: {
        i = 0 as ::core::ffi::c_int;
        while i < n1 {
            'port_c_scope_8956: {
                ie = *My_Cell1.offset(i as isize);
                'port_c_scope_8958: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n2 {
                        'port_c_scope_8962: {
                            'port_c_scope_8963: {
                                k = 0 as ::core::ffi::c_int;
                                while k < n3 {
                                    'port_c_scope_8967: {
                                        MN = i * n2 * n3 + j * n3 + k;
                                        val = *realgrid.offset(MN as isize);
                                        if fabs(val) > eps {
                                            'port_c_scope_8972: {
                                                fprintf(
                                                    fp,
                                                    b"%d %d %d %le\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    ie,
                                                    j,
                                                    k,
                                                    val,
                                                );
                                            }
                                        }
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print_Grid_Cell0(
    mut filename: *mut ::core::ffi::c_char,
    mut origin: *mut ::core::ffi::c_double,
    mut gtv: *mut [::core::ffi::c_double; 4],
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3s: ::core::ffi::c_int,
    mut Ngrid3e: ::core::ffi::c_int,
    mut R: *mut ::core::ffi::c_double,
    mut Cell0: *mut ::core::ffi::c_int,
    mut grid_value: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    printf(
        b"TRAN_Print_Grid outputfile=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    fp = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *origin.offset(1 as ::core::ffi::c_int as isize),
        *origin.offset(2 as ::core::ffi::c_int as isize),
        *origin.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9102: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_9272: {
                fprintf(
                    fp,
                    b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*gtv.offset(i as isize))[1 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[2 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[3 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    fprintf(
        fp,
        b"%d %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        Ngrid1,
        Ngrid2,
        Ngrid3s,
        Ngrid3e,
    );
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *R.offset(1 as ::core::ffi::c_int as isize),
        *R.offset(2 as ::core::ffi::c_int as isize),
        *R.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9105: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1 {
            'port_c_scope_9116: {
                ie = *Cell0.offset(i as isize);
                'port_c_scope_9118: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2 {
                        'port_c_scope_9122: {
                            fprintf(
                                fp,
                                b"%d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                j,
                            );
                            'port_c_scope_9124: {
                                k = Ngrid3s;
                                while k <= Ngrid3e {
                                    'port_c_scope_9136: {
                                        fprintf(
                                            fp,
                                            b"%le \0" as *const u8 as *const ::core::ffi::c_char,
                                            *grid_value.offset(
                                                (Ngrid2
                                                    * (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                    * ie
                                                    + (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                        * j
                                                    + k
                                                    - Ngrid3s)
                                                    as isize,
                                            ),
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print_Grid(
    mut filename: *mut ::core::ffi::c_char,
    mut origin: *mut ::core::ffi::c_double,
    mut gtv: *mut [::core::ffi::c_double; 4],
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3s: ::core::ffi::c_int,
    mut Ngrid3e: ::core::ffi::c_int,
    mut R: *mut ::core::ffi::c_double,
    mut grid_value: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    printf(
        b"TRAN_Print_Grid outputfile=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    fp = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *origin.offset(1 as ::core::ffi::c_int as isize),
        *origin.offset(2 as ::core::ffi::c_int as isize),
        *origin.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9374: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_9531: {
                fprintf(
                    fp,
                    b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*gtv.offset(i as isize))[1 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[2 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[3 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    fprintf(
        fp,
        b"%d %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        Ngrid1,
        Ngrid2,
        Ngrid3s,
        Ngrid3e,
    );
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *R.offset(1 as ::core::ffi::c_int as isize),
        *R.offset(2 as ::core::ffi::c_int as isize),
        *R.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9377: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1 {
            'port_c_scope_9388: {
                'port_c_scope_9389: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2 {
                        'port_c_scope_9393: {
                            fprintf(
                                fp,
                                b"%d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                j,
                            );
                            'port_c_scope_9395: {
                                k = Ngrid3s;
                                while k <= Ngrid3e {
                                    'port_c_scope_9407: {
                                        fprintf(
                                            fp,
                                            b"%le \0" as *const u8 as *const ::core::ffi::c_char,
                                            *grid_value.offset(
                                                (Ngrid2
                                                    * (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                    * i
                                                    + (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                        * j
                                                    + k
                                                    - Ngrid3s)
                                                    as isize,
                                            ),
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print_Grid_z(
    mut filename: *mut ::core::ffi::c_char,
    mut origin: *mut ::core::ffi::c_double,
    mut gtv: *mut [::core::ffi::c_double; 4],
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3s: ::core::ffi::c_int,
    mut Ngrid3e: ::core::ffi::c_int,
    mut R: *mut ::core::ffi::c_double,
    mut grid_value: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    printf(
        b"TRAN_Print_Grid outputfile=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    fp = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *origin.offset(1 as ::core::ffi::c_int as isize),
        *origin.offset(2 as ::core::ffi::c_int as isize),
        *origin.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9630: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_9787: {
                fprintf(
                    fp,
                    b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*gtv.offset(i as isize))[1 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[2 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[3 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    fprintf(
        fp,
        b"%d %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        Ngrid1,
        Ngrid2,
        Ngrid3s,
        Ngrid3e,
    );
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *R.offset(1 as ::core::ffi::c_int as isize),
        *R.offset(2 as ::core::ffi::c_int as isize),
        *R.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9633: {
        j = 0 as ::core::ffi::c_int;
        while j < Ngrid2 {
            'port_c_scope_9644: {
                'port_c_scope_9645: {
                    k = Ngrid3s;
                    while k <= Ngrid3e {
                        'port_c_scope_9649: {
                            fprintf(
                                fp,
                                b"%d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                j,
                                k,
                            );
                            'port_c_scope_9651: {
                                i = 0 as ::core::ffi::c_int;
                                while i < Ngrid1 {
                                    'port_c_scope_9663: {
                                        fprintf(
                                            fp,
                                            b"%le \0" as *const u8 as *const ::core::ffi::c_char,
                                            *grid_value.offset(
                                                (Ngrid2
                                                    * (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                    * i
                                                    + (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                        * j
                                                    + k
                                                    - Ngrid3s)
                                                    as isize,
                                            ),
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        k += 1;
                    }
                }
            }
            j += 1;
        }
    }
    fclose(fp);
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print_Grid_c(
    mut filenamer: *mut ::core::ffi::c_char,
    mut filenamei: *mut ::core::ffi::c_char,
    mut origin: *mut ::core::ffi::c_double,
    mut gtv: *mut [::core::ffi::c_double; 4],
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3s: ::core::ffi::c_int,
    mut Ngrid3e: ::core::ffi::c_int,
    mut R: *mut ::core::ffi::c_double,
    mut grid_value: *mut dcomplex,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    printf(
        b"TRAN_Print_Grid outputfile=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filenamer,
    );
    fp = fopen(filenamer, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *origin.offset(1 as ::core::ffi::c_int as isize),
        *origin.offset(2 as ::core::ffi::c_int as isize),
        *origin.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9887: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_10284: {
                fprintf(
                    fp,
                    b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*gtv.offset(i as isize))[1 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[2 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[3 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    fprintf(
        fp,
        b"%d %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        Ngrid1,
        Ngrid2,
        Ngrid3s,
        Ngrid3e,
    );
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *R.offset(1 as ::core::ffi::c_int as isize),
        *R.offset(2 as ::core::ffi::c_int as isize),
        *R.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9890: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1 {
            'port_c_scope_10143: {
                'port_c_scope_10144: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2 {
                        'port_c_scope_10148: {
                            fprintf(
                                fp,
                                b"%d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                j,
                            );
                            'port_c_scope_10150: {
                                k = Ngrid3s;
                                while k <= Ngrid3e {
                                    'port_c_scope_10162: {
                                        fprintf(
                                            fp,
                                            b"%le \0" as *const u8 as *const ::core::ffi::c_char,
                                            (*grid_value.offset(
                                                (Ngrid2
                                                    * (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                    * i
                                                    + (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                        * j
                                                    + k
                                                    - Ngrid3s)
                                                    as isize,
                                            ))
                                            .r,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    fclose(fp);
    printf(
        b"TRAN_Print_Grid outputfile=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filenamei,
    );
    fp = fopen(filenamei, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *origin.offset(1 as ::core::ffi::c_int as isize),
        *origin.offset(2 as ::core::ffi::c_int as isize),
        *origin.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9895: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_10053: {
                fprintf(
                    fp,
                    b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*gtv.offset(i as isize))[1 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[2 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[3 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    fprintf(
        fp,
        b"%d %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        Ngrid1,
        Ngrid2,
        Ngrid3s,
        Ngrid3e,
    );
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *R.offset(1 as ::core::ffi::c_int as isize),
        *R.offset(2 as ::core::ffi::c_int as isize),
        *R.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_9898: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1 {
            'port_c_scope_9909: {
                'port_c_scope_9910: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2 {
                        'port_c_scope_9914: {
                            fprintf(
                                fp,
                                b"%d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                j,
                            );
                            'port_c_scope_9916: {
                                k = Ngrid3s;
                                while k <= Ngrid3e {
                                    'port_c_scope_9928: {
                                        fprintf(
                                            fp,
                                            b"%le \0" as *const u8 as *const ::core::ffi::c_char,
                                            (*grid_value.offset(
                                                (Ngrid2
                                                    * (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                    * i
                                                    + (Ngrid3e - Ngrid3s + 1 as ::core::ffi::c_int)
                                                        * j
                                                    + k
                                                    - Ngrid3s)
                                                    as isize,
                                            ))
                                            .i,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print_Grid_v(
    mut filename: *mut ::core::ffi::c_char,
    mut origin: *mut ::core::ffi::c_double,
    mut gtv: *mut [::core::ffi::c_double; 4],
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3s: ::core::ffi::c_int,
    mut Ngrid3e: ::core::ffi::c_int,
    mut R: *mut ::core::ffi::c_double,
    mut grid_value: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut je: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    printf(
        b"TRAN_Print_Grid outputfile=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    fp = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *origin.offset(1 as ::core::ffi::c_int as isize),
        *origin.offset(2 as ::core::ffi::c_int as isize),
        *origin.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_10385: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_10532: {
                fprintf(
                    fp,
                    b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                    (*gtv.offset(i as isize))[1 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[2 as ::core::ffi::c_int as usize],
                    (*gtv.offset(i as isize))[3 as ::core::ffi::c_int as usize],
                );
            }
            i += 1;
        }
    }
    fprintf(
        fp,
        b"%d %d %d %d\n\0" as *const u8 as *const ::core::ffi::c_char,
        Ngrid1,
        Ngrid2,
        Ngrid3s,
        Ngrid3e,
    );
    fprintf(
        fp,
        b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        *R.offset(1 as ::core::ffi::c_int as isize),
        *R.offset(2 as ::core::ffi::c_int as isize),
        *R.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_10388: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1 {
            'port_c_scope_10399: {
                'port_c_scope_10400: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2 {
                        'port_c_scope_10404: {
                            je = j;
                            fprintf(
                                fp,
                                b"%d %d \0" as *const u8 as *const ::core::ffi::c_char,
                                i,
                                j,
                            );
                            'port_c_scope_10407: {
                                k = Ngrid3s;
                                while k <= Ngrid3e {
                                    'port_c_scope_10419: {
                                        fprintf(
                                            fp,
                                            b"%d %d %d %le\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            i,
                                            je,
                                            k,
                                            *(*(*grid_value.offset(j as isize)).offset(i as isize))
                                                .offset(k as isize),
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Print_Grid_Startv(
    mut filename: *mut ::core::ffi::c_char,
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3: ::core::ffi::c_int,
    mut Start: ::core::ffi::c_int,
    mut grid_value: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut je: ::core::ffi::c_int = 0;
    static mut eps: ::core::ffi::c_double = 1.0e-7f64;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut val: ::core::ffi::c_double = 0.;
    printf(
        b"TRAN_Print_Grid outputfile=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
        filename,
    );
    fp = fopen(filename, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    'port_c_scope_10631: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1 {
            'port_c_scope_10642: {
                'port_c_scope_10643: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2 {
                        'port_c_scope_10647: {
                            je = j + Start;
                            'port_c_scope_10649: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Ngrid3 {
                                    'port_c_scope_10653: {
                                        val = *(*(*grid_value.offset(j as isize))
                                            .offset(i as isize))
                                        .offset(k as isize);
                                        if fabs(val) > eps {
                                            fprintf(
                                                fp,
                                                b"%d %d %d %le\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                i,
                                                je,
                                                k,
                                                val,
                                            );
                                        }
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
