// Original source: source/jx_config.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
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
    fn ungetc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_logical(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
    fn input_intv(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_int,
        defval: *mut ::core::ffi::c_int,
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
pub const MAXBUF: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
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

#[no_mangle]
pub unsafe extern "C" fn read_jx_config(
    mut file: *mut ::core::ffi::c_char,
    mut Solver: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut error_code: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 3] = [0; 3];
    let mut i_vec2: [::core::ffi::c_int; 3] = [0; 3];
    let mut buf: [::core::ffi::c_char; MAXBUF as usize] = [0; MAXBUF as usize];
    let mut str: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut substr1: [::core::ffi::c_char; 16] = [0; 16];
    let mut substr2: [::core::ffi::c_char; 16] = [0; 16];
    let mut s1: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut s2: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut i4: ::core::ffi::c_int = 0;
    let mut i5: ::core::ffi::c_int = 0;
    let mut d1: ::core::ffi::c_double = 0.;
    let mut d2: ::core::ffi::c_double = 0.;
    let mut d3: ::core::ffi::c_double = 0.;
    let mut d4: ::core::ffi::c_double = 0.;
    let mut d5: ::core::ffi::c_double = 0.;
    if input_open(file) == 0 as ::core::ffi::c_int {
        'port_c_scope_2909: {
            error_code = 1 as ::core::ffi::c_int;
            return error_code;
        }
    }
    input_logical(
        b"Flag.PeriodicSum\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::flag_periodic_sum,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"Num.Poles\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::num_poles,
        60 as ::core::ffi::c_int,
    );
    i_vec2[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec2[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec2[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_intv(
        b"Num.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize] = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize] = i_vec[1 as ::core::ffi::c_int as usize];
    CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize] = i_vec[2 as ::core::ffi::c_int as usize];
    input_int(
        b"Num.ij.pairs\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::num_ij_total,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"Bunch.ij.pairs\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::num_ij_bunch,
        CGlobals::num_ij_total,
    );
    if CGlobals::num_ij_bunch > CGlobals::num_ij_total {
        'port_c_scope_2801: {
            CGlobals::num_ij_bunch = CGlobals::num_ij_total;
        }
    }
    CGlobals::id_atom = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::num_ij_total as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_2328: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::num_ij_total {
            'port_c_scope_2765: {
                let fresh0 = &raw mut *CGlobals::id_atom.offset(j as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(2 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            j += 1;
        }
    }
    CGlobals::id_cell = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::num_ij_total as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_2330: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::num_ij_total {
            'port_c_scope_2726: {
                let fresh1 = &raw mut *CGlobals::id_cell.offset(j as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(2 as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            j += 1;
        }
    }
    'port_c_scope_2331: {
        j = 0 as ::core::ffi::c_int;
        while j < CGlobals::num_ij_total {
            'port_c_scope_2657: {
                *(*CGlobals::id_atom.offset(j as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    -(1 as ::core::ffi::c_int);
                *(*CGlobals::id_atom.offset(j as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    -(1 as ::core::ffi::c_int);
                *(*CGlobals::id_cell.offset(j as isize)).offset(0 as ::core::ffi::c_int as isize) =
                    0 as ::core::ffi::c_int;
                *(*CGlobals::id_cell.offset(j as isize)).offset(1 as ::core::ffi::c_int as isize) =
                    0 as ::core::ffi::c_int;
                *(*CGlobals::id_cell.offset(j as isize)).offset(2 as ::core::ffi::c_int as isize) =
                    0 as ::core::ffi::c_int;
            }
            j += 1;
        }
    }
    if Solver == 3 as ::core::ffi::c_int && CGlobals::flag_periodic_sum == 0 as ::core::ffi::c_int {
        'port_c_scope_2364: {
            fp = input_find(b"<ijpairs.cellid\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_2550: {
                    'port_c_scope_2551: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::num_ij_total {
                            'port_c_scope_2562: {
                                fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%i %i %i %i %i\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*CGlobals::id_atom.offset(j as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::id_atom.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::id_cell.offset(j as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::id_cell.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::id_cell.offset(j as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                            }
                            j += 1;
                        }
                    }
                    ungetc('\n' as i32, fp);
                }
            }
        }
    } else {
        'port_c_scope_2365: {
            fp = input_find(b"<ijpairs.nocellid\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast::<FILE>() {
                'port_c_scope_2368: {
                    'port_c_scope_2478: {
                        j = 0 as ::core::ffi::c_int;
                        while j < CGlobals::num_ij_total {
                            'port_c_scope_2489: {
                                fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
                                sscanf(
                                    &raw mut buf as *mut ::core::ffi::c_char,
                                    b"%i %i\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*CGlobals::id_atom.offset(j as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::id_atom.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                            }
                            j += 1;
                        }
                    }
                    ungetc('\n' as i32, fp);
                }
            } else {
                fp = input_find(b"<ijpairs.cellid\0" as *const u8 as *const ::core::ffi::c_char);
                if fp != NULL.cast::<FILE>() {
                    'port_c_scope_2371: {
                        'port_c_scope_2372: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::num_ij_total {
                                'port_c_scope_2385: {
                                    fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
                                    sscanf(
                                        &raw mut buf as *mut ::core::ffi::c_char,
                                        b"%i %i %i %i %i\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*CGlobals::id_atom.offset(j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_int,
                                        (*CGlobals::id_atom.offset(j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_int,
                                        (*CGlobals::id_cell.offset(j as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_int,
                                        (*CGlobals::id_cell.offset(j as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_int,
                                        (*CGlobals::id_cell.offset(j as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_int,
                                    );
                                }
                                j += 1;
                            }
                        }
                        ungetc('\n' as i32, fp);
                    }
                }
            }
        }
    }
    input_logical(
        b"Flag.LNO\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::flag_LNO,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"LNO.occ.cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LNO_Occ_Cutoff,
        0.0f64,
    );
    error_code = 0 as ::core::ffi::c_int;
    return error_code;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    unsafe extern "C" {
        pub(super) static mut total_mem: ::core::ffi::c_double;
    }
    #[no_mangle]
    pub static mut filename_scfout: *mut ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
    #[no_mangle]
    pub static mut filename_jxconfig: *mut ::core::ffi::c_char =
        ::core::ptr::null::<::core::ffi::c_char>() as *mut ::core::ffi::c_char;
    #[no_mangle]
    pub static mut flag_periodic_sum: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut flag_minimal: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut num_poles: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut num_Kgrid: [::core::ffi::c_int; 3] = [0; 3];
    #[no_mangle]
    pub static mut num_ij_total: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut num_ij_bunch: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut id_atom: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut id_cell: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut flag_LNO: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut LNO_Occ_Cutoff: ::core::ffi::c_double = 0.;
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
