// Original source: source/intensity_map.c.
// /**********************************************************************
//   intensity_map.c:
//
//      intensity_map.c is a code to generate data for intensity map of the
//      unfolded spectral weight obtained by the unfolding procedure for bands.
//      The unfolded spectral weight w is smeared out by a Lorentzian function
//      w/((k/hk)^2+(e/he)^2+1), where k is momentum, and e is energy.
//
//      This code follows GNU-GPL.
//
//      Compile: gcc intensity_map.c -lm -o intensity_map
//
//      Usage:  ./intensity_map file -c 3 -k 0.2 -e 0.1 -l -10 -u 10 > outputfile
//
//        -c     column of spectral weight you analyze
//        -k     degree of smearing (Bohr^{-1}) in k-vector
//        -e     degree of smearing (eV) in energy
//        -l     lower bound of energy for drawing the map
//        -u     upper bound of energy for drawing the map
//
//   Log of intensity_map.c:
//
//      04/Feb/2016  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn fgetc(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn rewind(__stream: *mut FILE);
    fn atof(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_double;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn exit(__status: ::core::ffi::c_int) -> !;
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
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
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
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut q: ::core::ffi::c_int = 0;
    let mut po_c: ::core::ffi::c_int = 0;
    let mut po_k: ::core::ffi::c_int = 0;
    let mut po_e: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut po_l: ::core::ffi::c_int = 0;
    let mut po_u: ::core::ffi::c_int = 0;
    let mut l_i: ::core::ffi::c_int = 0;
    let mut u_i: ::core::ffi::c_int = 0;
    let mut c_i: ::core::ffi::c_int = 0;
    let mut k_i: ::core::ffi::c_int = 0;
    let mut e_i: ::core::ffi::c_int = 0;
    let mut nline: ::core::ffi::c_int = 0;
    let mut nelement: ::core::ffi::c_int = 0;
    let mut tnelement: ::core::ffi::c_int = 0;
    let mut column_index: ::core::ffi::c_int = 0;
    let mut kmesh: ::core::ffi::c_int = 0;
    let mut emesh: ::core::ffi::c_int = 0;
    let mut dk: ::core::ffi::c_double = 0.;
    let mut de: ::core::ffi::c_double = 0.;
    let mut hk: ::core::ffi::c_double = 0.;
    let mut he: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut eu: ::core::ffi::c_double = 0.;
    let mut el: ::core::ffi::c_double = 0.;
    let mut momentum: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut energy: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut weight: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut kmin: ::core::ffi::c_double = 0.;
    let mut kmax: ::core::ffi::c_double = 0.;
    let mut emin: ::core::ffi::c_double = 0.;
    let mut emax: ::core::ffi::c_double = 0.;
    let mut kv: ::core::ffi::c_double = 0.;
    let mut ev: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut se: ::core::ffi::c_double = 0.;
    let mut sk: ::core::ffi::c_double = 0.;
    let mut buf: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut token: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    po_c = 0 as ::core::ffi::c_int;
    po_k = 0 as ::core::ffi::c_int;
    po_e = 0 as ::core::ffi::c_int;
    po_l = 0 as ::core::ffi::c_int;
    po_u = 0 as ::core::ffi::c_int;
    'port_c_scope_3360: {
        i = 1 as ::core::ffi::c_int;
        while i < argc {
            'port_c_scope_4104: {
                if strcmp(
                    *argv.offset(i as isize),
                    b"-c\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_4209: {
                        po_c = 1 as ::core::ffi::c_int;
                        c_i = i;
                    }
                }
                if strcmp(
                    *argv.offset(i as isize),
                    b"-k\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_4185: {
                        po_k = 1 as ::core::ffi::c_int;
                        k_i = i;
                    }
                }
                if strcmp(
                    *argv.offset(i as isize),
                    b"-e\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_4161: {
                        po_e = 1 as ::core::ffi::c_int;
                        e_i = i;
                    }
                }
                if strcmp(
                    *argv.offset(i as isize),
                    b"-l\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_4137: {
                        po_l = 1 as ::core::ffi::c_int;
                        l_i = i;
                    }
                }
                if strcmp(
                    *argv.offset(i as isize),
                    b"-u\0" as *const u8 as *const ::core::ffi::c_char,
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_4111: {
                        po_u = 1 as ::core::ffi::c_int;
                        u_i = i;
                    }
                }
            }
            i += 1;
        }
    }
    if po_c == 0 as ::core::ffi::c_int
        || po_k == 0 as ::core::ffi::c_int
        || po_e == 0 as ::core::ffi::c_int
        || po_l == 0 as ::core::ffi::c_int
        || po_u == 0 as ::core::ffi::c_int
        || argc != 12 as ::core::ffi::c_int
    {
        'port_c_scope_4054: {
            printf(b"Invalid argument\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    }
    column_index = atoi(*argv.offset((c_i + 1 as ::core::ffi::c_int) as isize));
    hk = atof(*argv.offset((k_i + 1 as ::core::ffi::c_int) as isize));
    he = atof(*argv.offset((e_i + 1 as ::core::ffi::c_int) as isize));
    el = atof(*argv.offset((l_i + 1 as ::core::ffi::c_int) as isize));
    eu = atof(*argv.offset((u_i + 1 as ::core::ffi::c_int) as isize));
    fp1 = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast::<FILE>() {
        'port_c_scope_3679: {
            po = 0 as ::core::ffi::c_int;
            n = 0 as ::core::ffi::c_int;
            loop {
                'port_c_scope_3927: {
                    q = fgetc(fp1);
                    if q == '\n' as i32 {
                        po = 1 as ::core::ffi::c_int;
                    }
                    n += 1;
                }
                if !(po == 0 as ::core::ffi::c_int) {
                    break;
                }
            }
            buf = malloc(
                (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                    .wrapping_mul((n + 100 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_char;
            rewind(fp1);
            nline = 0 as ::core::ffi::c_int;
            while fgets(buf, n + 30 as ::core::ffi::c_int, fp1)
                != NULL.cast::<::core::ffi::c_char>()
            {
                'port_c_scope_3882: {
                    nline += 1;
                }
            }
            momentum = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(nline as size_t),
            ) as *mut ::core::ffi::c_double;
            energy = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(nline as size_t),
            ) as *mut ::core::ffi::c_double;
            weight = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(nline as size_t),
            ) as *mut ::core::ffi::c_double;
            rewind(fp1);
            tnelement = 0 as ::core::ffi::c_int;
            loop {
                ret = fscanf(
                    fp1,
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut tmp,
                );
                if !(ret != EOF) {
                    break;
                }
                'port_c_scope_3818: {
                    tnelement += 1;
                }
            }
            nelement = tnelement / nline;
            rewind(fp1);
            'port_c_scope_3708: {
                i = 0 as ::core::ffi::c_int;
                while i < nline {
                    'port_c_scope_3720: {
                        'port_c_scope_3721: {
                            j = 0 as ::core::ffi::c_int;
                            while j < nelement {
                                'port_c_scope_3725: {
                                    fscanf(
                                        fp1,
                                        b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut tmp,
                                    );
                                    if j == 0 as ::core::ffi::c_int {
                                        *momentum.offset(i as isize) = tmp;
                                    } else if j == 1 as ::core::ffi::c_int {
                                        *energy.offset(i as isize) = tmp;
                                    } else if j == column_index - 1 as ::core::ffi::c_int {
                                        *weight.offset(i as isize) = tmp;
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fclose(fp1);
        }
    } else {
        'port_c_scope_3680: {
            printf(
                b"could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    kmin = 100000.0f64;
    kmax = -100000.0f64;
    emin = 100000.0f64;
    emax = -100000.0f64;
    'port_c_scope_3372: {
        i = 0 as ::core::ffi::c_int;
        while i < nline {
            'port_c_scope_3577: {
                if *momentum.offset(i as isize) < kmin {
                    kmin = *momentum.offset(i as isize);
                }
                if kmax < *momentum.offset(i as isize) {
                    kmax = *momentum.offset(i as isize);
                }
                if *energy.offset(i as isize) < emin {
                    emin = *energy.offset(i as isize);
                }
                if emax < *energy.offset(i as isize) {
                    emax = *energy.offset(i as isize);
                }
            }
            i += 1;
        }
    }
    kmesh = 200 as ::core::ffi::c_int;
    emesh = 200 as ::core::ffi::c_int;
    dk = (kmax - kmin) / kmesh as ::core::ffi::c_double;
    de = (eu - el) / emesh as ::core::ffi::c_double;
    'port_c_scope_3377: {
        i = 0 as ::core::ffi::c_int;
        while i <= kmesh {
            'port_c_scope_3381: {
                kv = kmin + dk * i as ::core::ffi::c_double;
                'port_c_scope_3383: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= emesh {
                        'port_c_scope_3395: {
                            ev = el + de * j as ::core::ffi::c_double;
                            sum = 0.0f64;
                            'port_c_scope_3398: {
                                q = 0 as ::core::ffi::c_int;
                                while q < nline {
                                    'port_c_scope_3418: {
                                        se = (ev - *energy.offset(q as isize)) / hk;
                                        sk = (kv - *momentum.offset(q as isize)) / he;
                                        sum += *weight.offset(q as isize)
                                            / (se * se
                                                + sk * sk
                                                + 1 as ::core::ffi::c_int as ::core::ffi::c_double);
                                    }
                                    q += 1;
                                }
                            }
                            printf(
                                b"%15.12f %15.12f %15.12f\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                kv,
                                ev,
                                sum,
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    return 0;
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
