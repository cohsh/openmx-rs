// Original source: source/OpticalConductivityMain.c.
// /**********************************************************************
//   OpticalConductivityMain.c:
//
//      OpticalConductivityMain.c is a program code for calculating
//      optical conductivity of molecules within LDA or GGA.
//
//    usage:   thisprogram file.optical file.Dos.val file.opticaloutput
//
//   Log of OpticalConductivityMain.c:
//
//      1/Apr./2004  Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    pub(crate) fn setvbuf(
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn scanf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn malloc_multidimarray(
        r#type: *mut ::core::ffi::c_char,
        N: ::core::ffi::c_int,
        size: *mut ::core::ffi::c_int,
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
pub const fp_bsize: ::core::ffi::c_int = 1048576 as ::core::ffi::c_int;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

pub unsafe extern "C" fn file_read(
    mut fileopt: *mut ::core::ffi::c_char,
    mut fileeig: *mut ::core::ffi::c_char,
) {
    let mut erange: [::core::ffi::c_double; 2] = [0.; 2];
    let mut d_vec: [::core::ffi::c_double; 20] = [0.; 20];
    let mut buf: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut spin: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut i_vec2: [::core::ffi::c_int; 20] = [0; 20];
    let mut ie: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut iaxes: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut i2: ::core::ffi::c_int = 0;
    let mut i3: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut NJ: ::core::ffi::c_int = 0;
    input_open(fileopt);
    input_int(
        b"nspin\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::nspin,
        0 as ::core::ffi::c_int,
    );
    CGlobals::iemin0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::nspin + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::iemax0 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::nspin + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    erange[0 as ::core::ffi::c_int as usize] = -100.0f64;
    erange[1 as ::core::ffi::c_int as usize] = 100.0f64;
    CGlobals::freqmax = 100.0f64;
    printf(
        b" # freqmax=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::freqmax,
    );
    input_int(
        b"N\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut NJ,
        0 as ::core::ffi::c_int,
    );
    'port_c_scope_3142: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::nspin {
            'port_c_scope_3593: {
                *CGlobals::iemin0.offset(spin as isize) = 1 as ::core::ffi::c_int;
                *CGlobals::iemax0.offset(spin as isize) = NJ;
            }
            spin += 1;
        }
    }
    CGlobals::iemin = *CGlobals::iemin0.offset(0 as ::core::ffi::c_int as isize);
    'port_c_scope_3144: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::nspin {
            'port_c_scope_3555: {
                if CGlobals::iemin > *CGlobals::iemin0.offset(spin as isize) {
                    CGlobals::iemin = *CGlobals::iemin0.offset(spin as isize);
                }
            }
            spin += 1;
        }
    }
    CGlobals::iemax = *CGlobals::iemax0.offset(0 as ::core::ffi::c_int as isize);
    'port_c_scope_3146: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::nspin {
            'port_c_scope_3517: {
                if CGlobals::iemax < *CGlobals::iemax0.offset(spin as isize) {
                    CGlobals::iemax = *CGlobals::iemax0.offset(spin as isize);
                }
            }
            spin += 1;
        }
    }
    CGlobals::N_Jij = 4 as ::core::ffi::c_int;
    CGlobals::i_Jij[0 as ::core::ffi::c_int as usize] = CGlobals::nspin + 1 as ::core::ffi::c_int;
    CGlobals::i_Jij[1 as ::core::ffi::c_int as usize] =
        CGlobals::iemax - CGlobals::iemin + 1 as ::core::ffi::c_int;
    CGlobals::i_Jij[2 as ::core::ffi::c_int as usize] =
        CGlobals::i_Jij[1 as ::core::ffi::c_int as usize];
    CGlobals::i_Jij[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    CGlobals::Jij = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        CGlobals::N_Jij,
        &raw mut CGlobals::i_Jij as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    CGlobals::N_eig = 2 as ::core::ffi::c_int;
    CGlobals::i_eig[0 as ::core::ffi::c_int as usize] = CGlobals::nspin + 1 as ::core::ffi::c_int;
    CGlobals::i_eig[1 as ::core::ffi::c_int as usize] =
        CGlobals::iemax - CGlobals::iemin + 1 as ::core::ffi::c_int;
    CGlobals::eig = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        CGlobals::N_eig,
        &raw mut CGlobals::i_eig as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3157: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::nspin {
            'port_c_scope_3282: {
                'port_c_scope_3283: {
                    iaxes = 0 as ::core::ffi::c_int;
                    while iaxes < 3 as ::core::ffi::c_int {
                        'port_c_scope_3287: {
                            sprintf(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                b"<barJ.spin=%d.axis=%d\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                spin,
                                iaxes + 1 as ::core::ffi::c_int,
                            );
                            fp = input_find(&raw mut buf as *mut ::core::ffi::c_char);
                            if !fp.is_null() {
                                'port_c_scope_3291: {
                                    'port_c_scope_3309: {
                                        ia = 0 as ::core::ffi::c_int;
                                        while ia
                                            <= *CGlobals::iemax0.offset(spin as isize)
                                                - *CGlobals::iemin0.offset(spin as isize)
                                        {
                                            'port_c_scope_3313: {
                                                'port_c_scope_3314: {
                                                    ib = 0 as ::core::ffi::c_int;
                                                    while ib
                                                        <= *CGlobals::iemax0.offset(spin as isize)
                                                            - *CGlobals::iemin0
                                                                .offset(spin as isize)
                                                    {
                                                        'port_c_scope_3318: {
                                                            fscanf(
                                                                fp,
                                                                b"%le\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                (*(*(*CGlobals::Jij
                                                                    .offset(spin as isize))
                                                                .offset(ia as isize))
                                                                .offset(ib as isize))
                                                                .offset(iaxes as isize)
                                                                    as *mut ::core::ffi::c_double,
                                                            );
                                                        }
                                                        ib += 1;
                                                    }
                                                }
                                            }
                                            ia += 1;
                                        }
                                    }
                                }
                            } else {
                                'port_c_scope_3292: {
                                    printf(
                                        b"can not find the keyword %s\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut buf as *mut ::core::ffi::c_char,
                                    );
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                        }
                        iaxes += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    input_close();
    input_open(fileeig);
    sprintf(
        &raw mut buf as *mut ::core::ffi::c_char,
        b"<Eigenvalues\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp = input_find(&raw mut buf as *mut ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_3168: {
            'port_c_scope_3169: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::nspin {
                    'port_c_scope_3173: {
                        fscanf(
                            fp,
                            b"%d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut i1,
                            &raw mut i1,
                            &raw mut i1,
                        );
                        'port_c_scope_3175: {
                            ie = *CGlobals::iemin0.offset(spin as isize);
                            while ie <= *CGlobals::iemax0.offset(spin as isize) {
                                'port_c_scope_3179: {
                                    fscanf(
                                        fp,
                                        b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                        (*CGlobals::eig.offset(spin as isize)).offset(
                                            (ie - *CGlobals::iemin0.offset(spin as isize)) as isize,
                                        )
                                            as *mut ::core::ffi::c_double,
                                    );
                                }
                                ie += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    input_close();
}
pub unsafe extern "C" fn input_ask() {
    CGlobals::gaussian = 1 as ::core::ffi::c_int as ::core::ffi::c_double / eV2Hartree;
    CGlobals::Temp = 0.03f64 / eV2Hartree;
    CGlobals::Nbin = 1000 as ::core::ffi::c_int;
    printf(
        b" # gaussian=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::gaussian,
    );
    printf(b" freqmax (Hartree)=? \0" as *const u8 as *const ::core::ffi::c_char);
    scanf(
        b" %lf\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::freqmax,
    );
    printf(b" freq mesh=? \0" as *const u8 as *const ::core::ffi::c_char);
    scanf(
        b" %d\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Nbin,
    );
}
pub unsafe extern "C" fn Fermi(mut ene: ::core::ffi::c_double) -> ::core::ffi::c_double {
    if ene > 10.0f64 {
        return 0.0f64;
    }
    if ene < -10.0f64 {
        return 1.0f64;
    }
    return 1.0f64 / (1.0f64 + exp(ene));
}
pub unsafe extern "C" fn calc_opticalconductivity(mut fileout: *mut ::core::ffi::c_char) {
    let mut ie: ::core::ffi::c_int = 0;
    let mut ia: ::core::ffi::c_int = 0;
    let mut ib: ::core::ffi::c_int = 0;
    let mut iaxis1: ::core::ffi::c_int = 0;
    let mut iaxis2: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut iewidth: ::core::ffi::c_int = 0;
    let mut iestart: ::core::ffi::c_int = 0;
    let mut ieend: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_double = 0.;
    let mut val: ::core::ffi::c_double = 0.;
    let mut xa: ::core::ffi::c_double = 0.;
    let mut pi2: ::core::ffi::c_double = 0.;
    let mut thermal: ::core::ffi::c_double = 0.;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    fp = fopen(fileout, b"w\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_4573: {
            setvbuf(
                fp,
                &raw mut buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            printf(
                b"can not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                fileout,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    pi2 = sqrt(PI);
    CGlobals::N_dos = 4 as ::core::ffi::c_int;
    CGlobals::i_dos[0 as ::core::ffi::c_int as usize] = CGlobals::nspin + 1 as ::core::ffi::c_int;
    CGlobals::i_dos[1 as ::core::ffi::c_int as usize] = CGlobals::Nbin;
    CGlobals::i_dos[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    CGlobals::i_dos[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    CGlobals::dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        CGlobals::N_dos,
        &raw mut CGlobals::i_dos as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    CGlobals::ene = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::Nbin as size_t),
    ) as *mut ::core::ffi::c_double;
    printf(
        b" # D_freq=%lf\n\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::freqmax / CGlobals::Nbin as ::core::ffi::c_double,
    );
    'port_c_scope_3819: {
        ie = 0 as ::core::ffi::c_int;
        while ie < CGlobals::Nbin {
            'port_c_scope_4471: {
                *CGlobals::ene.offset(ie as isize) = 0.0f64
                    + CGlobals::freqmax * ie as ::core::ffi::c_double
                        / CGlobals::Nbin as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_3820: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::nspin {
            'port_c_scope_4402: {
                'port_c_scope_4403: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < CGlobals::Nbin {
                        'port_c_scope_4407: {
                            'port_c_scope_4408: {
                                iaxis1 = 0 as ::core::ffi::c_int;
                                while iaxis1 < 3 as ::core::ffi::c_int {
                                    'port_c_scope_4412: {
                                        'port_c_scope_4413: {
                                            iaxis2 = 0 as ::core::ffi::c_int;
                                            while iaxis2 < 3 as ::core::ffi::c_int {
                                                'port_c_scope_4417: {
                                                    *(*(*(*CGlobals::dos.offset(spin as isize))
                                                        .offset(ie as isize))
                                                    .offset(iaxis1 as isize))
                                                    .offset(iaxis2 as isize) = 0.0f64;
                                                }
                                                iaxis2 += 1;
                                            }
                                        }
                                    }
                                    iaxis1 += 1;
                                }
                            }
                        }
                        ie += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    iewidth = (CGlobals::gaussian / CGlobals::freqmax
        * CGlobals::Nbin as ::core::ffi::c_double
        * 5.0f64) as ::core::ffi::c_int;
    printf(
        b"# iewidth=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        iewidth,
    );
    'port_c_scope_3823: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::nspin {
            'port_c_scope_3972: {
                'port_c_scope_3973: {
                    iaxis1 = 2 as ::core::ffi::c_int;
                    while iaxis1 <= 2 as ::core::ffi::c_int {
                        'port_c_scope_3977: {
                            'port_c_scope_3978: {
                                iaxis2 = 2 as ::core::ffi::c_int;
                                while iaxis2 <= 2 as ::core::ffi::c_int {
                                    'port_c_scope_3982: {
                                        'port_c_scope_3983: {
                                            ia = 0 as ::core::ffi::c_int;
                                            while ia
                                                < *CGlobals::iemax0.offset(spin as isize)
                                                    - *CGlobals::iemin0.offset(spin as isize)
                                                    + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_3987: {
                                                    'port_c_scope_3988: {
                                                        ib = 0 as ::core::ffi::c_int;
                                                        while ib
                                                            < *CGlobals::iemax0
                                                                .offset(spin as isize)
                                                                - *CGlobals::iemin0
                                                                    .offset(spin as isize)
                                                                + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_3992: {
                                                                w = *(*CGlobals::eig
                                                                    .offset(spin as isize))
                                                                .offset(ib as isize)
                                                                    - *(*CGlobals::eig
                                                                        .offset(spin as isize))
                                                                    .offset(ia as isize);
                                                                thermal = Fermi(
                                                                    *(*CGlobals::eig
                                                                        .offset(spin as isize))
                                                                    .offset(ia as isize)
                                                                        / CGlobals::Temp,
                                                                ) - Fermi(
                                                                    *(*CGlobals::eig
                                                                        .offset(spin as isize))
                                                                    .offset(ib as isize)
                                                                        / CGlobals::Temp,
                                                                );
                                                                printf(
                                                                    b"%d %d eig=%lf\n\0" as *const u8
                                                                        as *const ::core::ffi::c_char,
                                                                    ia,
                                                                    ib,
                                                                    w,
                                                                );
                                                                if w > 0.0f64 && thermal > 1.0e-3f64
                                                                {
                                                                    'port_c_scope_3998: {
                                                                        val = -thermal
                                                                            * *(*(*(*CGlobals::Jij.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(ia as isize))
                                                                            .offset(ib as isize))
                                                                            .offset(
                                                                                iaxis1 as isize,
                                                                            )
                                                                            * *(*(*(*CGlobals::Jij.offset(
                                                                                spin as isize,
                                                                            ))
                                                                            .offset(ib as isize))
                                                                            .offset(ia as isize))
                                                                            .offset(
                                                                                iaxis2 as isize,
                                                                            )
                                                                            / w;
                                                                        printf(
                                                                            b"%d %lf (%lf %lf) %le \n\0" as *const u8
                                                                                as *const ::core::ffi::c_char,
                                                                            spin,
                                                                            w,
                                                                            *(*CGlobals::eig.offset(spin as isize)).offset(ib as isize),
                                                                            *(*CGlobals::eig.offset(spin as isize)).offset(ia as isize),
                                                                            val,
                                                                        );
                                                                        xa = w / CGlobals::freqmax * CGlobals::Nbin as ::core::ffi::c_double;
                                                                        iecenter = xa
                                                                            as ::core::ffi::c_int;
                                                                        iestart =
                                                                            iecenter - iewidth;
                                                                        if iestart < 0 as ::core::ffi::c_int {
                                                                            iestart = 0 as ::core::ffi::c_int;
                                                                        }
                                                                        ieend = iecenter + iewidth;
                                                                        if ieend >= CGlobals::Nbin {
                                                                            ieend = CGlobals::Nbin - 1 as ::core::ffi::c_int;
                                                                        }
                                                                        if iestart >= CGlobals::Nbin
                                                                        {
                                                                            ieend = -(1 as ::core::ffi::c_int);
                                                                        }
                                                                        if ieend < 0 as ::core::ffi::c_int {
                                                                            iestart = CGlobals::Nbin;
                                                                        }
                                                                        'port_c_scope_4009: {
                                                                            ie = iestart;
                                                                            while ie < ieend {
                                                                                'port_c_scope_4013: {
                                                                                    xa = (*CGlobals::ene
                                                                                        .offset(
                                                                                        ie as isize,
                                                                                    ) - w)
                                                                                        / CGlobals::gaussian;
                                                                                    *(*(*(*CGlobals::dos.offset(spin as isize)).offset(ie as isize))
                                                                                        .offset(iaxis1 as isize))
                                                                                        .offset(iaxis2 as isize)
                                                                                        += val * exp(-xa * xa) / (CGlobals::gaussian * pi2);
                                                                                }
                                                                                ie += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            ib += 1;
                                                        }
                                                    }
                                                }
                                                ia += 1;
                                            }
                                        }
                                    }
                                    iaxis2 += 1;
                                }
                            }
                        }
                        iaxis1 += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    iaxis1 = 2 as ::core::ffi::c_int;
    iaxis2 = 2 as ::core::ffi::c_int;
    'port_c_scope_3826: {
        ie = 0 as ::core::ffi::c_int;
        while ie < CGlobals::Nbin {
            'port_c_scope_3838: {
                if CGlobals::nspin == 0 as ::core::ffi::c_int {
                    'port_c_scope_3841: {
                        fprintf(
                            fp,
                            b"%d %lf %lf %lf \n\0" as *const u8 as *const ::core::ffi::c_char,
                            ie,
                            *CGlobals::ene.offset(ie as isize),
                            *(*(*(*CGlobals::dos.offset(0 as ::core::ffi::c_int as isize))
                                .offset(ie as isize))
                            .offset(iaxis1 as isize))
                            .offset(iaxis2 as isize),
                            *(*(*(*CGlobals::dos.offset(0 as ::core::ffi::c_int as isize))
                                .offset(ie as isize))
                            .offset(iaxis1 as isize))
                            .offset(iaxis2 as isize),
                        );
                    }
                } else if CGlobals::nspin == 1 as ::core::ffi::c_int {
                    'port_c_scope_3844: {
                        fprintf(
                            fp,
                            b"%d %lf %lf %lf \n\0" as *const u8 as *const ::core::ffi::c_char,
                            ie,
                            *CGlobals::ene.offset(ie as isize),
                            *(*(*(*CGlobals::dos.offset(0 as ::core::ffi::c_int as isize))
                                .offset(ie as isize))
                            .offset(iaxis1 as isize))
                            .offset(iaxis2 as isize),
                            *(*(*(*CGlobals::dos.offset(1 as ::core::ffi::c_int as isize))
                                .offset(ie as isize))
                            .offset(iaxis1 as isize))
                            .offset(iaxis2 as isize),
                        );
                    }
                }
            }
            ie += 1;
        }
    }
    fclose(fp);
}
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if argc < 4 as ::core::ffi::c_int {
        'port_c_scope_4661: {
            printf(
                b"usage :  thisprogram file.optical file.Dos.val file.opticaloutput\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    file_read(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        *argv.offset(2 as ::core::ffi::c_int as isize),
    );
    input_ask();
    calc_opticalconductivity(*argv.offset(3 as ::core::ffi::c_int as isize));
    return 0 as ::core::ffi::c_int;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    pub static mut iemin0: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut iemax0: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut iemin: ::core::ffi::c_int = 0;
    pub static mut iemax: ::core::ffi::c_int = 0;
    pub static mut Jij: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut N_Jij: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    pub static mut i_Jij: [::core::ffi::c_int; 4] = [0; 4];
    pub static mut eig: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut N_eig: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
    pub static mut i_eig: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut nspin: ::core::ffi::c_int = 0;
    pub static mut gaussian: ::core::ffi::c_double = 0.;
    pub static mut Temp: ::core::ffi::c_double = 0.;
    pub static mut Nbin: ::core::ffi::c_int = 0;
    pub static mut dos: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut N_dos: ::core::ffi::c_int = 0;
    pub static mut i_dos: [::core::ffi::c_int; 10] = [0; 10];
    pub static mut ene: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut freqmax: ::core::ffi::c_double = 0.;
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

pub const YOUSO10: ::core::ffi::c_int = 500;
