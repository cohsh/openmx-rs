// Original source: source/bandgnu13.c.
// /*
//   H. Kino
//
//   usage:
//
//   > bandgnu  foo.Band
//   foo.Band is an output of openmx
//
//   > gnuplot foo.GNUBAND
//
//
// *  2002/5/13 bug fix, and change gnuplot output
//
// */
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
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn snprintf(
        __s: *mut ::core::ffi::c_char,
        __maxlen: size_t,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn strrchr(
        __s: *const ::core::ffi::c_char,
        __c: ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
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
#[no_mangle]
pub unsafe extern "C" fn len3(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_double = 0.;
    let mut v: [::core::ffi::c_double; 4] = [0.; 4];
    r = 0.0f64;
    'port_c_scope_3347: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_3359: {
                v[i as usize] = *a.offset(i as isize) - *b.offset(i as isize);
                r += v[i as usize] * v[i as usize];
            }
            i += 1;
        }
    }
    return sqrt(r);
}
#[no_mangle]
pub unsafe extern "C" fn vk_rtv(
    mut vk: *mut ::core::ffi::c_double,
    mut rtv: *mut [::core::ffi::c_double; 4],
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut v: [::core::ffi::c_double; 4] = [0.; 4];
    'port_c_scope_3419: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_3449: {
                v[i as usize] = 0.0f64;
                'port_c_scope_3451: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_3455: {
                            v[i as usize] = v[i as usize]
                                + *vk.offset(j as isize) * (*rtv.offset(j as isize))[i as usize];
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3420: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            *vk.offset(i as isize) = v[i as usize];
            i += 1;
        }
    };
}
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    static mut Unit0: [::core::ffi::c_double; MUNIT as usize] = [27.2113845f64, 1.0f64];
    static mut Unitname0: [*mut ::core::ffi::c_char; MUNIT as usize] = [
        b"eV\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"Hartree\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut iunit: ::core::ffi::c_int = 0;
    let mut Unit: ::core::ffi::c_double = 0.;
    let mut Unitname: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut maxneig: ::core::ffi::c_int = 0;
    let mut mspin: ::core::ffi::c_int = 0;
    let mut ChemP: ::core::ffi::c_double = 0.;
    let mut buf: [::core::ffi::c_char; MAXBUF as usize] = [0; MAXBUF as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    static mut m_perpath: ::core::ffi::c_int = 0;
    static mut i_perpath: ::core::ffi::c_int = 0;
    let mut nkpath: ::core::ffi::c_int = 0;
    let mut n_perpath: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut kpath: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut kname: *mut *mut *mut ::core::ffi::c_char =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_char>();
    let mut EIGEN: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut kline: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut ik: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut meig: ::core::ffi::c_int = 0;
    let mut vk: [::core::ffi::c_double; 4] = [0.; 4];
    let mut ovk: [[::core::ffi::c_double; 4]; 3] = [[0.; 4]; 3];
    let mut ymin: ::core::ffi::c_double = 0.;
    let mut ymax: ::core::ffi::c_double = 0.;
    let mut ymin1: ::core::ffi::c_double = 0.;
    let mut ymax1: ::core::ffi::c_double = 0.;
    let mut fname: [::core::ffi::c_char; 800] = [0; 800];
    let mut fnamedat1: [[::core::ffi::c_char; 800]; 3] = [[0; 800]; 3];
    let mut pos_dot: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut ticsname: [::core::ffi::c_char; 800] = [0; 800];
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    if argc != 2 as ::core::ffi::c_int {
        'port_c_scope_5973: {
            printf(
                b"usage: %s foo.Band\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(0 as ::core::ffi::c_int as isize),
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    iunit = 0 as ::core::ffi::c_int;
    Unit = Unit0[iunit as usize];
    Unitname = Unitname0[iunit as usize];
    fp = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp == 0 as *mut FILE {
        'port_c_scope_5902: {
            printf(
                b"can not open a file: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    fscanf(
        fp,
        b"%d %d  %lf\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut maxneig,
        &raw mut mspin,
        &raw mut ChemP,
    );
    fscanf(
        fp,
        b"%lf %lf %lf %lf %lf %lf %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        (&raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double)
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    fscanf(
        fp,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut nkpath,
    );
    n_perpath = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    kpath = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3547: {
        i = 0 as ::core::ffi::c_int;
        while i <= nkpath {
            'port_c_scope_5716: {
                let fresh0 = &raw mut *kpath.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_5718: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_5722: {
                            let fresh1 = &raw mut *(*kpath.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(4 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    kname = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_char>() as size_t)
            .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_char;
    'port_c_scope_3549: {
        i = 0 as ::core::ffi::c_int;
        while i <= nkpath {
            'port_c_scope_5643: {
                let fresh2 = &raw mut *kname.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                        .wrapping_mul(4 as size_t),
                ) as *mut *mut ::core::ffi::c_char;
                'port_c_scope_5645: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_5649: {
                            let fresh3 = &raw mut *(*kname.offset(i as isize)).offset(j as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                    .wrapping_mul(100 as size_t),
                            ) as *mut ::core::ffi::c_char;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_3550: {
        i = 1 as ::core::ffi::c_int;
        while i <= nkpath {
            'port_c_scope_5526: {
                fscanf(
                    fp,
                    b"%d %lf %lf %lf  %lf %lf %lf  %s %s\0" as *const u8
                        as *const ::core::ffi::c_char,
                    n_perpath.offset(i as isize) as *mut ::core::ffi::c_int,
                    (*(*kpath.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    (*(*kpath.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    (*(*kpath.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    (*(*kpath.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize))
                        .offset(1 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    (*(*kpath.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    (*(*kpath.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                        as *mut ::core::ffi::c_double,
                    *(*kname.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                    *(*kname.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                );
            }
            i += 1;
        }
    }
    m_perpath = 0 as ::core::ffi::c_int;
    'port_c_scope_3552: {
        i = 1 as ::core::ffi::c_int;
        while i <= nkpath {
            if m_perpath < *n_perpath.offset(i as isize) {
                m_perpath = *n_perpath.offset(i as isize);
            }
            i += 1;
        }
    }
    EIGEN = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((mspin + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3554: {
        i = 0 as ::core::ffi::c_int;
        while i < mspin + 1 as ::core::ffi::c_int {
            'port_c_scope_5331: {
                let fresh4 = &raw mut *EIGEN.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_5333: {
                    j = 0 as ::core::ffi::c_int;
                    while j < nkpath + 1 as ::core::ffi::c_int {
                        'port_c_scope_5337: {
                            let fresh5 = &raw mut *(*EIGEN.offset(i as isize)).offset(j as isize);
                            *fresh5 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul((m_perpath + 1 as ::core::ffi::c_int) as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_5339: {
                                k = 0 as ::core::ffi::c_int;
                                while k < m_perpath + 1 as ::core::ffi::c_int {
                                    'port_c_scope_5343: {
                                        let fresh6 = &raw mut *(*(*EIGEN.offset(i as isize))
                                            .offset(j as isize))
                                        .offset(k as isize);
                                        *fresh6 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    (maxneig + 1 as ::core::ffi::c_int) as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_5345: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l <= maxneig {
                                                'port_c_scope_5349: {
                                                    *(*(*(*EIGEN.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize))
                                                    .offset(l as isize) = 0.0f64;
                                                }
                                                l += 1;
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
    kline = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((nkpath + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3556: {
        j = 0 as ::core::ffi::c_int;
        while j < nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_5282: {
                let fresh7 = &raw mut *kline.offset(j as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((m_perpath + 1 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            j += 1;
        }
    }
    meig = maxneig;
    *(*kline.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize) =
        0.0f64;
    'port_c_scope_3559: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_5014: {
                'port_c_scope_5015: {
                    i_perpath = 1 as ::core::ffi::c_int;
                    while i_perpath <= *n_perpath.offset(ik as isize) {
                        'port_c_scope_5019: {
                            'port_c_scope_5020: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= mspin {
                                    'port_c_scope_5024: {
                                        fscanf(
                                            fp,
                                            b"%d %lf %lf %lf\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut n1,
                                            (&raw mut vk as *mut ::core::ffi::c_double)
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            (&raw mut vk as *mut ::core::ffi::c_double)
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            (&raw mut vk as *mut ::core::ffi::c_double)
                                                .offset(3 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                        );
                                        vk_rtv(
                                            &raw mut vk as *mut ::core::ffi::c_double,
                                            &raw mut rtv as *mut [::core::ffi::c_double; 4],
                                        );
                                        if i_perpath == 1 as ::core::ffi::c_int {
                                            'port_c_scope_5113: {
                                                if ik == 1 as ::core::ffi::c_int {
                                                    'port_c_scope_5153: {
                                                        *(*kline.offset(ik as isize))
                                                            .offset(i_perpath as isize) = 0.0f64;
                                                    }
                                                } else {
                                                    'port_c_scope_5154: {
                                                        *(*kline.offset(ik as isize))
                                                            .offset(i_perpath as isize) = *(*kline
                                                            .offset(
                                                                (ik - 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ))
                                                        .offset(*n_perpath.offset(
                                                            (ik - 1 as ::core::ffi::c_int) as isize,
                                                        )
                                                            as isize);
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_5114: {
                                                *(*kline.offset(ik as isize))
                                                    .offset(i_perpath as isize) = *(*kline
                                                    .offset(ik as isize))
                                                .offset(
                                                    (i_perpath - 1 as ::core::ffi::c_int) as isize,
                                                ) + len3(
                                                    &raw mut vk as *mut ::core::ffi::c_double,
                                                    &raw mut *(&raw mut ovk
                                                        as *mut [::core::ffi::c_double; 4])
                                                        .offset(spin as isize)
                                                        as *mut ::core::ffi::c_double,
                                                );
                                            }
                                        }
                                        'port_c_scope_5028: {
                                            i = 1 as ::core::ffi::c_int;
                                            while i <= 3 as ::core::ffi::c_int {
                                                ovk[spin as usize][i as usize] = vk[i as usize];
                                                i += 1;
                                            }
                                        }
                                        if meig > n1 {
                                            meig = n1;
                                        }
                                        'port_c_scope_5030: {
                                            l = 1 as ::core::ffi::c_int;
                                            while l <= n1 {
                                                'port_c_scope_5034: {
                                                    fscanf(
                                                        fp,
                                                        b"%lf\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        (*(*(*EIGEN.offset(spin as isize))
                                                            .offset(ik as isize))
                                                        .offset(i_perpath as isize))
                                                        .offset(l as isize)
                                                            as *mut ::core::ffi::c_double,
                                                    );
                                                }
                                                l += 1;
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                        i_perpath += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    ymin = 100000.0f64;
    'port_c_scope_3561: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_4927: {
                'port_c_scope_4928: {
                    i_perpath = 1 as ::core::ffi::c_int;
                    while i_perpath <= *n_perpath.offset(ik as isize) {
                        'port_c_scope_4932: {
                            'port_c_scope_4933: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= mspin {
                                    'port_c_scope_4937: {
                                        if ymin
                                            > *(*(*(*EIGEN.offset(spin as isize))
                                                .offset(ik as isize))
                                            .offset(i_perpath as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                        {
                                            'port_c_scope_4940: {
                                                ymin = *(*(*(*EIGEN.offset(spin as isize))
                                                    .offset(ik as isize))
                                                .offset(i_perpath as isize))
                                                .offset(1 as ::core::ffi::c_int as isize);
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                        i_perpath += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    ymax = -100000.0f64;
    'port_c_scope_3563: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_4838: {
                'port_c_scope_4839: {
                    i_perpath = 1 as ::core::ffi::c_int;
                    while i_perpath <= *n_perpath.offset(ik as isize) {
                        'port_c_scope_4843: {
                            'port_c_scope_4844: {
                                spin = 0 as ::core::ffi::c_int;
                                while spin <= mspin {
                                    'port_c_scope_4848: {
                                        if ymax
                                            < *(*(*(*EIGEN.offset(spin as isize))
                                                .offset(ik as isize))
                                            .offset(i_perpath as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                        {
                                            'port_c_scope_4851: {
                                                ymax = *(*(*(*EIGEN.offset(spin as isize))
                                                    .offset(ik as isize))
                                                .offset(i_perpath as isize))
                                                .offset(meig as isize);
                                            }
                                        }
                                    }
                                    spin += 1;
                                }
                            }
                        }
                        i_perpath += 1;
                    }
                }
            }
            ik += 1;
        }
    }
    ymax1 = (ymax - ymin) * 1.1f64 + ymin;
    ymin1 = -(ymax - ymin) * 1.1f64 + ymax;
    fclose(fp);
    'port_c_scope_3567: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= mspin {
            'port_c_scope_4359: {
                strncpy(
                    &raw mut *(&raw mut fnamedat1 as *mut [::core::ffi::c_char; 800])
                        .offset(spin as isize) as *mut ::core::ffi::c_char,
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                    (::core::mem::size_of::<[::core::ffi::c_char; 800]>() as size_t)
                        .wrapping_sub(1 as size_t),
                );
                fnamedat1[spin as usize][(::core::mem::size_of::<[::core::ffi::c_char; 800]>()
                    as usize)
                    .wrapping_sub(1 as usize) as usize] = '\0' as i32 as ::core::ffi::c_char;
                pos_dot = strrchr(
                    &raw mut *(&raw mut fnamedat1 as *mut [::core::ffi::c_char; 800])
                        .offset(spin as isize) as *mut ::core::ffi::c_char,
                    '.' as i32,
                );
                if !pos_dot.is_null() {
                    *pos_dot = '\0' as i32 as ::core::ffi::c_char;
                }
                'port_c_scope_4364: {
                    let mut len: size_t = strlen(
                        &raw mut *(&raw mut fnamedat1 as *mut [::core::ffi::c_char; 800])
                            .offset(spin as isize)
                            as *mut ::core::ffi::c_char,
                    );
                    let mut n: ::core::ffi::c_int = snprintf(
                        (&raw mut *(&raw mut fnamedat1 as *mut [::core::ffi::c_char; 800])
                            .offset(spin as isize)
                            as *mut ::core::ffi::c_char)
                            .offset(len as isize),
                        (::core::mem::size_of::<[::core::ffi::c_char; 800]>() as size_t)
                            .wrapping_sub(len),
                        b".BANDDAT%d\0" as *const u8 as *const ::core::ffi::c_char,
                        spin + 1 as ::core::ffi::c_int,
                    );
                    if n < 0 as ::core::ffi::c_int
                        || n as size_t
                            >= (::core::mem::size_of::<[::core::ffi::c_char; 800]>() as usize)
                                .wrapping_sub(len as usize)
                    {
                        'port_c_scope_4648: {
                            fprintf(
                                CGlobals::stderr,
                                b"file name is too long: %s\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                *argv.offset(1 as ::core::ffi::c_int as isize),
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
                fp = fopen(
                    &raw mut *(&raw mut fnamedat1 as *mut [::core::ffi::c_char; 800])
                        .offset(spin as isize) as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp == NULL.cast() {
                    'port_c_scope_4611: {
                        printf(
                            b"can not open a file %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut fname as *mut ::core::ffi::c_char,
                        );
                        exit(10 as ::core::ffi::c_int);
                    }
                }
                'port_c_scope_4366: {
                    ik = 2 as ::core::ffi::c_int;
                    while ik <= nkpath {
                        'port_c_scope_4475: {
                            k = 0 as ::core::ffi::c_int;
                            'port_c_scope_4477: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= 10 as ::core::ffi::c_int {
                                    'port_c_scope_4489: {
                                        if (ymin1 - ChemP) * Unit
                                            + (ymax1 - ymin1) * Unit * i as ::core::ffi::c_double
                                                / 10 as ::core::ffi::c_int as ::core::ffi::c_double
                                            > 0 as ::core::ffi::c_int as ::core::ffi::c_double
                                            && k == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_4535: {
                                                fprintf(
                                                    fp,
                                                    b"%lf %lf\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*kline.offset(ik as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize),
                                                    0.0f64,
                                                );
                                                k = 1 as ::core::ffi::c_int;
                                            }
                                        }
                                        fprintf(
                                            fp,
                                            b"%lf %lf\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *(*kline.offset(ik as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            (ymin1 - ChemP) * Unit
                                                + (ymax1 - ymin1)
                                                    * Unit
                                                    * i as ::core::ffi::c_double
                                                    / 10 as ::core::ffi::c_int
                                                        as ::core::ffi::c_double,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            fprintf(fp, b"\n\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        ik += 1;
                    }
                }
                'port_c_scope_4367: {
                    l = 1 as ::core::ffi::c_int;
                    while l <= meig {
                        'port_c_scope_4377: {
                            'port_c_scope_4378: {
                                ik = 1 as ::core::ffi::c_int;
                                while ik <= nkpath {
                                    'port_c_scope_4382: {
                                        'port_c_scope_4383: {
                                            i_perpath = 1 as ::core::ffi::c_int;
                                            while i_perpath <= *n_perpath.offset(ik as isize) {
                                                'port_c_scope_4396: {
                                                    fprintf(
                                                        fp,
                                                        b"%lf %15.12f\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*kline.offset(ik as isize))
                                                            .offset(i_perpath as isize),
                                                        (*(*(*(*EIGEN.offset(spin as isize))
                                                            .offset(ik as isize))
                                                        .offset(i_perpath as isize))
                                                        .offset(l as isize)
                                                            - ChemP)
                                                            * Unit,
                                                    );
                                                }
                                                i_perpath += 1;
                                            }
                                        }
                                        fprintf(
                                            fp,
                                            b"\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                    ik += 1;
                                }
                            }
                        }
                        l += 1;
                    }
                }
                fclose(fp);
            }
            spin += 1;
        }
    }
    strncpy(
        &raw mut fname as *mut ::core::ffi::c_char,
        *argv.offset(1 as ::core::ffi::c_int as isize),
        (::core::mem::size_of::<[::core::ffi::c_char; 800]>() as size_t).wrapping_sub(1 as size_t),
    );
    fname[(::core::mem::size_of::<[::core::ffi::c_char; 800]>() as usize).wrapping_sub(1 as usize)
        as usize] = '\0' as i32 as ::core::ffi::c_char;
    pos_dot = strrchr(&raw mut fname as *mut ::core::ffi::c_char, '.' as i32);
    if !pos_dot.is_null() {
        *pos_dot = '\0' as i32 as ::core::ffi::c_char;
    }
    'port_c_scope_3572: {
        let mut len: size_t = strlen(&raw mut fname as *mut ::core::ffi::c_char);
        let mut suffix: *const ::core::ffi::c_char =
            b".GNUBAND\0" as *const u8 as *const ::core::ffi::c_char;
        if len.wrapping_add(strlen(suffix)).wrapping_add(1 as size_t)
            > ::core::mem::size_of::<[::core::ffi::c_char; 800]>() as usize
        {
            'port_c_scope_4263: {
                fprintf(
                    CGlobals::stderr,
                    b"file name is too long: %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                );
                exit(10 as ::core::ffi::c_int);
            }
        }
        strcat(&raw mut fname as *mut ::core::ffi::c_char, suffix);
    }
    fp = fopen(
        &raw mut fname as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp == NULL.cast() {
        'port_c_scope_4215: {
            printf(
                b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut fname as *mut ::core::ffi::c_char,
            );
            exit(10 as ::core::ffi::c_int);
        }
    }
    printf(
        b"%s is made\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut fname as *mut ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"set style data lines\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"set nokey\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"set zeroaxis\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"set ytics 1\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"set mytics 5\n\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fprintf(
        fp,
        b"set xra [%lf:%lf]\n\0" as *const u8 as *const ::core::ffi::c_char,
        *(*kline.offset(1 as ::core::ffi::c_int as isize)).offset(1 as ::core::ffi::c_int as isize),
        *(*kline.offset(nkpath as isize)).offset(*n_perpath.offset(nkpath as isize) as isize),
    );
    fprintf(
        fp,
        b"set yra [%lf:%lf]\n\0" as *const u8 as *const ::core::ffi::c_char,
        (ymin1 - ChemP) * Unit,
        (ymax1 - ChemP) * Unit,
    );
    fprintf(
        fp,
        b"set ylabel \"%s\"\n\0" as *const u8 as *const ::core::ffi::c_char,
        Unitname,
    );
    fprintf(
        fp,
        b"set xtics (\0" as *const u8 as *const ::core::ffi::c_char,
    );
    'port_c_scope_3584: {
        ik = 1 as ::core::ffi::c_int;
        while ik <= nkpath {
            'port_c_scope_3958: {
                if ik == 1 as ::core::ffi::c_int {
                    'port_c_scope_3982: {
                        strcpy(
                            &raw mut ticsname as *mut ::core::ffi::c_char,
                            *(*kname.offset(ik as isize)).offset(1 as ::core::ffi::c_int as isize),
                        );
                    }
                } else {
                    'port_c_scope_3983: {
                        if strcmp(
                            *(*kname.offset(ik as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*kname.offset((ik - 1 as ::core::ffi::c_int) as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_3986: {
                                strcpy(
                                    &raw mut ticsname as *mut ::core::ffi::c_char,
                                    *(*kname.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                );
                            }
                        } else {
                            'port_c_scope_3987: {
                                sprintf(
                                    &raw mut ticsname as *mut ::core::ffi::c_char,
                                    b"%s,%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*kname.offset((ik - 1 as ::core::ffi::c_int) as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*kname.offset(ik as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                );
                            }
                        }
                    }
                }
                fprintf(
                    fp,
                    b"\"%s\" %lf, \0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut ticsname as *mut ::core::ffi::c_char,
                    *(*kline.offset(ik as isize)).offset(1 as ::core::ffi::c_int as isize),
                );
            }
            ik += 1;
        }
    }
    fprintf(
        fp,
        b"\"%s\" %lf)\n\0" as *const u8 as *const ::core::ffi::c_char,
        *(*kname.offset(nkpath as isize)).offset(2 as ::core::ffi::c_int as isize),
        *(*kline.offset(nkpath as isize)).offset(*n_perpath.offset(nkpath as isize) as isize),
    );
    fprintf(
        fp,
        b"plot \"%s\"\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut *(&raw mut fnamedat1 as *mut [::core::ffi::c_char; 800])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
    );
    if mspin == 1 as ::core::ffi::c_int {
        'port_c_scope_3879: {
            fprintf(
                fp,
                b", \"%s\"\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut *(&raw mut fnamedat1 as *mut [::core::ffi::c_char; 800])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_3880: {
            fprintf(fp, b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    fprintf(fp, b"pause -1\0" as *const u8 as *const ::core::ffi::c_char);
    fclose(fp);
    free(n_perpath as *mut ::core::ffi::c_void);
    'port_c_scope_3591: {
        i = 0 as ::core::ffi::c_int;
        while i <= nkpath {
            'port_c_scope_3808: {
                'port_c_scope_3809: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_3824: {
                            free(*(*kpath.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*kpath.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kpath as *mut ::core::ffi::c_void);
    'port_c_scope_3593: {
        i = 0 as ::core::ffi::c_int;
        while i <= nkpath {
            'port_c_scope_3751: {
                'port_c_scope_3752: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_3767: {
                            free(*(*kname.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*kname.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(kname as *mut ::core::ffi::c_void);
    'port_c_scope_3595: {
        i = 0 as ::core::ffi::c_int;
        while i < mspin + 1 as ::core::ffi::c_int {
            'port_c_scope_3648: {
                'port_c_scope_3649: {
                    j = 0 as ::core::ffi::c_int;
                    while j < nkpath + 1 as ::core::ffi::c_int {
                        'port_c_scope_3665: {
                            'port_c_scope_3666: {
                                k = 0 as ::core::ffi::c_int;
                                while k < m_perpath + 1 as ::core::ffi::c_int {
                                    'port_c_scope_3685: {
                                        free(
                                            *(*(*EIGEN.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            free(*(*EIGEN.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*EIGEN.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(EIGEN as *mut ::core::ffi::c_void);
    'port_c_scope_3597: {
        j = 0 as ::core::ffi::c_int;
        while j < nkpath + 1 as ::core::ffi::c_int {
            'port_c_scope_3611: {
                free(*kline.offset(j as isize) as *mut ::core::ffi::c_void);
            }
            j += 1;
        }
    }
    free(kline as *mut ::core::ffi::c_void);
    return 0;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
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

pub const MAXBUF: ::core::ffi::c_int = 1024;

pub const fp_bsize: ::core::ffi::c_int = 1048576;

pub const MUNIT: ::core::ffi::c_int = 2;
