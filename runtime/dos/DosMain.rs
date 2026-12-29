// Original source: source/DosMain.c.
// /*
//
//   Usage:   thisprogram   Cgra.Dos.val Cgra.Dos.vec
//
//   output: Cgra.DOS.Tetrahedron
//           Cgra.PDOS.Tetrahedron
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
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
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strtok(
        __s: *mut ::core::ffi::c_char,
        __delim: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn index(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn rindex(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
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
    fn input_doublev(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_double,
        defval: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_intv(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_int,
        defval: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn malloc_multidimarray(
        r#type: *mut ::core::ffi::c_char,
        N: ::core::ffi::c_int,
        size: *mut ::core::ffi::c_int,
    ) -> *mut ::core::ffi::c_void;
    fn OrderE0(e: *mut ::core::ffi::c_double, n: ::core::ffi::c_int);
    fn OrderE(e: *mut ::core::ffi::c_double, a: *mut ::core::ffi::c_double, n: ::core::ffi::c_int);
    fn ATM_Dos(
        et: *mut ::core::ffi::c_double,
        e: *mut ::core::ffi::c_double,
        dos: *mut ::core::ffi::c_double,
    );
    fn ATM_Spectrum(
        et: *mut ::core::ffi::c_double,
        at: *mut ::core::ffi::c_double,
        e: *mut ::core::ffi::c_double,
        spectrum: *mut ::core::ffi::c_double,
    );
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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut file_eg: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut file_ev: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut mode: ::core::ffi::c_int = 0;
    let mut NonCol: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut emax: ::core::ffi::c_double = 0.;
    let mut emin: ::core::ffi::c_double = 0.;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut SpinP_switch: ::core::ffi::c_int = 0;
    let mut Kgrid: [::core::ffi::c_int; 3] = [0; 3];
    let mut atomnum: ::core::ffi::c_int = 0;
    let mut SpeciesNum: ::core::ffi::c_int = 0;
    let mut ChemP: ::core::ffi::c_double = 0.;
    let mut WhatSpecies: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Spe_Total_CNO: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MaxL: ::core::ffi::c_int = 0;
    let mut Angle0_Spin: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Angle1_Spin: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut ko: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Spe_Num_Relation: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut gaussian: ::core::ffi::c_double = 0.;
    let mut Dos_N: ::core::ffi::c_int = 0;
    let mut Max_tnoA: ::core::ffi::c_int = 0;
    let mut basename: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    file_eg = *argv.offset(1 as ::core::ffi::c_int as isize);
    file_ev = *argv.offset(2 as ::core::ffi::c_int as isize);
    input_file_eg(
        file_eg,
        &raw mut mode,
        &raw mut NonCol,
        &raw mut n,
        &raw mut emin,
        &raw mut emax,
        &raw mut iemin,
        &raw mut iemax,
        &raw mut SpinP_switch,
        &raw mut Kgrid as *mut ::core::ffi::c_int,
        &raw mut atomnum,
        &raw mut WhatSpecies,
        &raw mut SpeciesNum,
        &raw mut Spe_Total_CNO,
        &raw mut Max_tnoA,
        &raw mut MaxL,
        &raw mut Spe_Num_CBasis,
        &raw mut Spe_Num_Relation,
        &raw mut ChemP,
        &raw mut Angle0_Spin,
        &raw mut Angle1_Spin,
        &raw mut ko,
    );
    input_file_ev(
        file_ev,
        mode,
        NonCol,
        Max_tnoA,
        &raw mut Kgrid as *mut ::core::ffi::c_int,
        SpinP_switch,
        iemin,
        iemax,
        atomnum,
        WhatSpecies,
        Spe_Total_CNO,
        &raw mut ev,
        ChemP,
    );
    Delete_path_extension(file_eg, &raw mut basename as *mut ::core::ffi::c_char);
    'port_c_scope_22158: {
        let mut todo: ::core::ffi::c_int = 0;
        let mut method: ::core::ffi::c_int = 0;
        let mut pdos_n: ::core::ffi::c_int = 0;
        let mut pdos_atoms: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
        input_main(
            mode,
            &raw mut Kgrid as *mut ::core::ffi::c_int,
            atomnum,
            &raw mut method,
            &raw mut todo,
            &raw mut gaussian,
            &raw mut pdos_n,
            &raw mut pdos_atoms,
        );
        if method == 1 as ::core::ffi::c_int {
            'port_c_scope_22765: {
                let mut de: ::core::ffi::c_double = 0.001f64 / eV2Hartree;
                Dos_N = ((emax - emin) / de) as ::core::ffi::c_int;
            }
        } else if method == 4 as ::core::ffi::c_int {
            'port_c_scope_22768: {
                Dos_N = iemax - iemin + 1 as ::core::ffi::c_int;
            }
        } else {
            'port_c_scope_22769: {
                Dos_N = ((emax - emin) / gaussian
                    * 5 as ::core::ffi::c_int as ::core::ffi::c_double)
                    as ::core::ffi::c_int;
            }
        }
        if todo == 1 as ::core::ffi::c_int {
            'port_c_scope_22170: {
                match method {
                    1 => {
                        Dos_Tetrahedron(
                            &raw mut basename as *mut ::core::ffi::c_char,
                            Dos_N,
                            Kgrid[0 as ::core::ffi::c_int as usize],
                            Kgrid[1 as ::core::ffi::c_int as usize],
                            Kgrid[2 as ::core::ffi::c_int as usize],
                            SpinP_switch,
                            ko,
                            ev,
                            iemax - iemin + 1 as ::core::ffi::c_int,
                            emin,
                            emax,
                            iemin,
                            iemax,
                            WhatSpecies,
                            Spe_Total_CNO,
                            atomnum,
                        );
                    }
                    2 => {
                        if mode == 5 as ::core::ffi::c_int {
                            'port_c_scope_22621: {
                                DosDC_Gaussian(
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    atomnum,
                                    Dos_N,
                                    gaussian,
                                    SpinP_switch,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                );
                            }
                        } else {
                            'port_c_scope_22622: {
                                Dos_Gaussian(
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    Dos_N,
                                    gaussian,
                                    Kgrid[0 as ::core::ffi::c_int as usize],
                                    Kgrid[1 as ::core::ffi::c_int as usize],
                                    Kgrid[2 as ::core::ffi::c_int as usize],
                                    SpinP_switch,
                                    ko,
                                    ev,
                                    iemax - iemin + 1 as ::core::ffi::c_int,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                    atomnum,
                                );
                            }
                        }
                    }
                    4 => {
                        if mode == 6 as ::core::ffi::c_int {
                            'port_c_scope_22530: {
                                Dos_NEGF(
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    b"NEGF\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    Dos_N,
                                    SpinP_switch,
                                    ko,
                                    ev,
                                    iemax - iemin + 1 as ::core::ffi::c_int,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                    atomnum,
                                );
                            }
                        } else if mode == 7 as ::core::ffi::c_int {
                            'port_c_scope_22533: {
                                Dos_NEGF(
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    b"Gaussian\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    Dos_N,
                                    SpinP_switch,
                                    ko,
                                    ev,
                                    iemax - iemin + 1 as ::core::ffi::c_int,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                    atomnum,
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
        } else if todo == 2 as ::core::ffi::c_int {
            'port_c_scope_22173: {
                match method {
                    1 => {
                        Spectra_Tetrahedron(
                            pdos_n,
                            pdos_atoms,
                            &raw mut basename as *mut ::core::ffi::c_char,
                            Dos_N,
                            Kgrid[0 as ::core::ffi::c_int as usize],
                            Kgrid[1 as ::core::ffi::c_int as usize],
                            Kgrid[2 as ::core::ffi::c_int as usize],
                            SpinP_switch,
                            ko,
                            ev,
                            iemax - iemin + 1 as ::core::ffi::c_int,
                            emin,
                            emax,
                            iemin,
                            iemax,
                            atomnum,
                            WhatSpecies,
                            Spe_Total_CNO,
                            MaxL,
                            Spe_Num_CBasis,
                            Spe_Num_Relation,
                        );
                    }
                    2 => {
                        if mode == 5 as ::core::ffi::c_int {
                            'port_c_scope_22315: {
                                SpectraDC_Gaussian(
                                    pdos_n,
                                    pdos_atoms,
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    Dos_N,
                                    gaussian,
                                    Kgrid[0 as ::core::ffi::c_int as usize],
                                    Kgrid[1 as ::core::ffi::c_int as usize],
                                    Kgrid[2 as ::core::ffi::c_int as usize],
                                    SpinP_switch,
                                    ko,
                                    ev,
                                    iemax - iemin + 1 as ::core::ffi::c_int,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    atomnum,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                    MaxL,
                                    Spe_Num_CBasis,
                                    Spe_Num_Relation,
                                );
                            }
                        } else {
                            'port_c_scope_22316: {
                                Spectra_Gaussian(
                                    pdos_n,
                                    pdos_atoms,
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    Dos_N,
                                    gaussian,
                                    Kgrid[0 as ::core::ffi::c_int as usize],
                                    Kgrid[1 as ::core::ffi::c_int as usize],
                                    Kgrid[2 as ::core::ffi::c_int as usize],
                                    SpinP_switch,
                                    ko,
                                    ev,
                                    iemax - iemin + 1 as ::core::ffi::c_int,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    atomnum,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                    MaxL,
                                    Spe_Num_CBasis,
                                    Spe_Num_Relation,
                                );
                            }
                        }
                    }
                    4 => {
                        if mode == 6 as ::core::ffi::c_int {
                            'port_c_scope_22186: {
                                Spectra_NEGF(
                                    pdos_n,
                                    pdos_atoms,
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    b"NEGF\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    Dos_N,
                                    SpinP_switch,
                                    ko,
                                    ev,
                                    iemax - iemin + 1 as ::core::ffi::c_int,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    atomnum,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                    MaxL,
                                    Spe_Num_CBasis,
                                    Spe_Num_Relation,
                                );
                            }
                        } else if mode == 7 as ::core::ffi::c_int {
                            'port_c_scope_22189: {
                                Spectra_NEGF(
                                    pdos_n,
                                    pdos_atoms,
                                    &raw mut basename as *mut ::core::ffi::c_char,
                                    b"Gaussian\0" as *const u8 as *const ::core::ffi::c_char
                                        as *mut ::core::ffi::c_char,
                                    Dos_N,
                                    SpinP_switch,
                                    ko,
                                    ev,
                                    iemax - iemin + 1 as ::core::ffi::c_int,
                                    emin,
                                    emax,
                                    iemin,
                                    iemax,
                                    atomnum,
                                    WhatSpecies,
                                    Spe_Total_CNO,
                                    MaxL,
                                    Spe_Num_CBasis,
                                    Spe_Num_Relation,
                                );
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    exit(0 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn Delete_path_extension(
    mut s0: *mut ::core::ffi::c_char,
    mut r0: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    c = rindex(s0, '/' as i32);
    if !c.is_null() {
        'port_c_scope_3523: {
            strcpy(r0, c.offset(1 as ::core::ffi::c_int as isize));
        }
    } else {
        'port_c_scope_3524: {
            strcpy(r0, s0);
        }
    }
    printf(b"<%s>\n\0" as *const u8 as *const ::core::ffi::c_char, r0);
    if strlen(r0) == 0 as size_t {
        'port_c_scope_3499: {
            return NULL.cast();
        }
    }
    c = index(r0, '.' as i32);
    if !c.is_null() {
        'port_c_scope_3478: {
            *c = '\0' as i32 as ::core::ffi::c_char;
        }
    }
    printf(b"<%s>\n\0" as *const u8 as *const ::core::ffi::c_char, r0);
    return r0;
}
#[no_mangle]
pub unsafe extern "C" fn Dos_Histgram(
    mut basename: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
) {
    let mut ie: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut eg: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    printf(b"<Dos_Histgram> start\n\0" as *const u8 as *const ::core::ffi::c_char);
    if strlen(basename) == 0 as size_t {
        'port_c_scope_23549: {
            strcpy(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"DOS.Histgram\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_23550: {
            sprintf(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"%s.DOS.Histgram\0" as *const u8 as *const ::core::ffi::c_char,
                basename,
            );
        }
    }
    fp_Dos = fopen(
        &raw mut file_Dos as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_Dos == NULL.cast() {
        'port_c_scope_23523: {
            #[cfg(xt3)]
            crate::OpticalConductivityMain::setvbuf(
                fp_Dos.cast(),
                fp_buf.as_mut_ptr(),
                crate::OpticalConductivityMain::_IOFBF,
                fp_bsize as size_t,
            );
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_Dos as *mut ::core::ffi::c_char,
            );
            return;
        }
    }
    printf(
        b"<Dos_Histgram> make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_Dos as *mut ::core::ffi::c_char,
    );
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 2 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_22982: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_23434: {
                *DosE.offset(ie as isize) = Dos_emin
                    + (Dos_emax - Dos_emin) * ie as ::core::ffi::c_double
                        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_22983: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_23397: {
                'port_c_scope_23398: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_23402: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) = 0.0f64;
                        }
                        ie += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_22984: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_23230: {
                'port_c_scope_23231: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= knum_i - 1 as ::core::ffi::c_int {
                        'port_c_scope_23235: {
                            'port_c_scope_23236: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= knum_j - 1 as ::core::ffi::c_int {
                                    'port_c_scope_23240: {
                                        'port_c_scope_23241: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= knum_k - 1 as ::core::ffi::c_int {
                                                'port_c_scope_23245: {
                                                    'port_c_scope_23246: {
                                                        ieg = 0 as ::core::ffi::c_int;
                                                        while ieg < neg {
                                                            'port_c_scope_23250: {
                                                                eg = *(*(*(*(*EIGEN
                                                                    .offset(spin as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(ieg as isize);
                                                                x = (eg - Dos_emin)
                                                                    / (Dos_emax - Dos_emin)
                                                                    * (Dos_N
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as ::core::ffi::c_double;
                                                                iecenter = x as ::core::ffi::c_int;
                                                                if iecenter
                                                                    >= 0 as ::core::ffi::c_int
                                                                    && iecenter < Dos_N
                                                                {
                                                                    *(*Dos.offset(spin as isize))
                                                                        .offset(
                                                                            iecenter as isize,
                                                                        ) = *(*Dos
                                                                        .offset(spin as isize))
                                                                    .offset(iecenter as isize)
                                                                        + 1.0f64;
                                                                }
                                                            }
                                                            ieg += 1;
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
            }
            spin += 1;
        }
    }
    factor = eV2Hartree
        * knum_i as ::core::ffi::c_double
        * knum_j as ::core::ffi::c_double
        * knum_k as ::core::ffi::c_double
        * (Dos_emax - Dos_emin)
        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    factor = 1.0f64 / factor;
    'port_c_scope_22987: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_23144: {
                'port_c_scope_23145: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_23149: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) =
                                *(*Dos.offset(spin as isize)).offset(ie as isize) * factor;
                        }
                        ie += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_23045: {
            'port_c_scope_23089: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_23093: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            -*(*Dos.offset(1 as ::core::ffi::c_int as isize)).offset(ie as isize),
                        );
                    }
                    ie += 1;
                }
            }
        }
    } else {
        'port_c_scope_23046: {
            'port_c_scope_23047: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_23051: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize)
                                * 2.0f64,
                        );
                    }
                    ie += 1;
                }
            }
        }
    }
    if !fp_Dos.is_null() {
        fclose(fp_Dos);
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_22991: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_23003: {
                free(*Dos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Dos_Gaussian(
    mut basename: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut Dos_Gaussian: ::core::ffi::c_double,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
) {
    let mut pi2: ::core::ffi::c_double = 0.;
    let mut iewidth: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut eg: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut xa: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut wval: ::core::ffi::c_double = 0.;
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    printf(b"<Dos_Gaussian> start\n\0" as *const u8 as *const ::core::ffi::c_char);
    if strlen(basename) == 0 as size_t {
        'port_c_scope_4671: {
            strcpy(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"DOS.Gaussian\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_4672: {
            sprintf(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"%s.DOS.Gaussian\0" as *const u8 as *const ::core::ffi::c_char,
                basename,
            );
        }
    }
    fp_Dos = fopen(
        &raw mut file_Dos as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_Dos == NULL.cast() {
        'port_c_scope_4642: {
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_Dos as *mut ::core::ffi::c_char,
            );
            return;
        }
    }
    printf(
        b"<Dos_Gaussian> make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_Dos as *mut ::core::ffi::c_char,
    );
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 2 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3602: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_4548: {
                *DosE.offset(ie as isize) = Dos_emin
                    + (Dos_emax - Dos_emin) * ie as ::core::ffi::c_double
                        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_3603: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_4511: {
                'port_c_scope_4512: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_4516: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) = 0.0f64;
                        }
                        ie += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    pi2 = sqrt(PI);
    iewidth = (Dos_Gaussian * 3.0f64 / (Dos_emax - Dos_emin)
        * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        + 3 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    printf(
        b"Gaussian width=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        iewidth,
    );
    'port_c_scope_3607: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_4128: {
                'port_c_scope_4129: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= knum_i - 1 as ::core::ffi::c_int {
                        'port_c_scope_4133: {
                            'port_c_scope_4134: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= knum_j - 1 as ::core::ffi::c_int {
                                    'port_c_scope_4138: {
                                        'port_c_scope_4139: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= knum_k - 1 as ::core::ffi::c_int {
                                                'port_c_scope_4143: {
                                                    'port_c_scope_4144: {
                                                        ieg = 0 as ::core::ffi::c_int;
                                                        while ieg < neg {
                                                            'port_c_scope_4148: {
                                                                wval = 0.0f64;
                                                                'port_c_scope_4150: {
                                                                    GA_AN = 0 as ::core::ffi::c_int;
                                                                    while GA_AN < atomnum {
                                                                        'port_c_scope_4340: {
                                                                            wanA = *WhatSpecies
                                                                                .offset(
                                                                                    GA_AN as isize,
                                                                                );
                                                                            tnoA = *Spe_Total_CNO
                                                                                .offset(
                                                                                    wanA as isize,
                                                                                );
                                                                            'port_c_scope_4343: {
                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                while i1 < tnoA {
                                                                                    'port_c_scope_4347: {
                                                                                        wval
                                                                                            += *(*(*(*(*(*(*ev.offset(spin as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(GA_AN as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(ieg as isize);
                                                                                    }
                                                                                    i1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        GA_AN += 1;
                                                                    }
                                                                }
                                                                eg = *(*(*(*(*EIGEN
                                                                    .offset(spin as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(ieg as isize);
                                                                x = (eg - Dos_emin)
                                                                    / (Dos_emax - Dos_emin)
                                                                    * (Dos_N
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as ::core::ffi::c_double;
                                                                iecenter = x as ::core::ffi::c_int;
                                                                iemin = iecenter - iewidth;
                                                                iemax = iecenter + iewidth;
                                                                if iemin < 0 as ::core::ffi::c_int {
                                                                    iemin = 0 as ::core::ffi::c_int;
                                                                }
                                                                if iemax >= Dos_N {
                                                                    iemax = Dos_N
                                                                        - 1 as ::core::ffi::c_int;
                                                                }
                                                                if 0 as ::core::ffi::c_int <= iemin
                                                                    && iemin < Dos_N
                                                                    && 0 as ::core::ffi::c_int
                                                                        <= iemax
                                                                    && iemax < Dos_N
                                                                {
                                                                    'port_c_scope_4160: {
                                                                        'port_c_scope_4161: {
                                                                            ie = iemin;
                                                                            while ie <= iemax {
                                                                                'port_c_scope_4165: {
                                                                                    xa = (eg - *DosE.offset(ie as isize)) / Dos_Gaussian;
                                                                                    *(*Dos.offset(spin as isize)).offset(ie as isize)
                                                                                        += wval * exp(-xa * xa) / (Dos_Gaussian * pi2);
                                                                                }
                                                                                ie += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                            ieg += 1;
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
            }
            spin += 1;
        }
    }
    factor = 1.0f64
        / (eV2Hartree
            * knum_i as ::core::ffi::c_double
            * knum_j as ::core::ffi::c_double
            * knum_k as ::core::ffi::c_double);
    'port_c_scope_3609: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_3809: {
                'port_c_scope_3810: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_4064: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) =
                                *(*Dos.offset(spin as isize)).offset(ie as isize) * factor;
                        }
                        ie += 1;
                    }
                }
                h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                    - *DosE.offset(0 as ::core::ffi::c_int as isize))
                    / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                    * eV2Hartree;
                sw = 2 as ::core::ffi::c_int;
                if sw == 1 as ::core::ffi::c_int {
                    'port_c_scope_3815: {
                        'port_c_scope_3944: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_3948: {
                                    s1 = 0.0f64;
                                    'port_c_scope_3950: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_3995: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 1;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (0.5f64
                                        * (*(*Dos.offset(spin as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        + s1)
                                        * h;
                                }
                                q += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_3816: {
                        'port_c_scope_3817: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_3821: {
                                    s1 = 0.0f64;
                                    s2 = 0.0f64;
                                    'port_c_scope_3824: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_3907: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    'port_c_scope_3825: {
                                        ie = 2 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_3881: {
                                                s2 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (*(*Dos.offset(spin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        + 4.0f64 * s1
                                        + 2.0f64 * s2
                                        + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        * h
                                        / 3.0f64;
                                }
                                q += 1;
                            }
                        }
                    }
                }
            }
            spin += 1;
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_3670: {
            'port_c_scope_3735: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_3739: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            -*(*Dos.offset(1 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                        );
                    }
                    ie += 1;
                }
            }
        }
    } else {
        'port_c_scope_3671: {
            'port_c_scope_3672: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_3676: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize)
                                * 2.0f64,
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize)
                                * 2.0f64,
                        );
                    }
                    ie += 1;
                }
            }
        }
    }
    if !fp_Dos.is_null() {
        fclose(fp_Dos);
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_3613: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_3626: {
                free(*Dos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn DosDC_Gaussian(
    mut basename: *mut ::core::ffi::c_char,
    mut atomnum: ::core::ffi::c_int,
    mut Dos_N: ::core::ffi::c_int,
    mut Dos_Gaussian: ::core::ffi::c_double,
    mut SpinP_switch: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
) {
    let mut pi2: ::core::ffi::c_double = 0.;
    let mut iewidth: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut eg: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut xa: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    printf(b"<Dos_Gaussian> start\n\0" as *const u8 as *const ::core::ffi::c_char);
    if strlen(basename) == 0 as size_t {
        'port_c_scope_5719: {
            strcpy(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"DOS.Gaussian\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_5720: {
            sprintf(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"%s.DOS.Gaussian\0" as *const u8 as *const ::core::ffi::c_char,
                basename,
            );
        }
    }
    fp_Dos = fopen(
        &raw mut file_Dos as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_Dos == NULL.cast() {
        'port_c_scope_5693: {
            #[cfg(xt3)]
            crate::OpticalConductivityMain::setvbuf(
                fp_Dos.cast(),
                fp_buf.as_mut_ptr(),
                crate::OpticalConductivityMain::_IOFBF,
                fp_bsize as size_t,
            );
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_Dos as *mut ::core::ffi::c_char,
            );
            return;
        }
    }
    printf(
        b"<Dos_Gaussian> make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_Dos as *mut ::core::ffi::c_char,
    );
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 2 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_4746: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_5604: {
                *DosE.offset(ie as isize) = Dos_emin
                    + (Dos_emax - Dos_emin) * ie as ::core::ffi::c_double
                        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_4747: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_5567: {
                'port_c_scope_5568: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_5572: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) = 0.0f64;
                        }
                        ie += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    pi2 = sqrt(PI);
    iewidth = (Dos_Gaussian * 3.0f64 / (Dos_emax - Dos_emin)
        * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        + 3 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    printf(
        b"Gaussian width=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
        iewidth,
    );
    'port_c_scope_4751: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_5251: {
                'port_c_scope_5252: {
                    GA_AN = 0 as ::core::ffi::c_int;
                    while GA_AN < atomnum {
                        'port_c_scope_5256: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_5259: {
                                ieg = 0 as ::core::ffi::c_int;
                                while ieg
                                    < *(*CGlobals::Msize1.offset(spin as isize))
                                        .offset(GA_AN as isize)
                                {
                                    'port_c_scope_5263: {
                                        eg = *(*(*CGlobals::EigenE.offset(spin as isize))
                                            .offset(GA_AN as isize))
                                        .offset(ieg as isize);
                                        x = (eg - Dos_emin) / (Dos_emax - Dos_emin)
                                            * (Dos_N - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                        iecenter = x as ::core::ffi::c_int;
                                        iemin = iecenter - iewidth;
                                        iemax = iecenter + iewidth;
                                        if iemin < 0 as ::core::ffi::c_int {
                                            iemin = 0 as ::core::ffi::c_int;
                                        }
                                        if iemax >= Dos_N {
                                            iemax = Dos_N - 1 as ::core::ffi::c_int;
                                        }
                                        if 0 as ::core::ffi::c_int <= iemin
                                            && iemin < Dos_N
                                            && 0 as ::core::ffi::c_int <= iemax
                                            && iemax < Dos_N
                                        {
                                            'port_c_scope_5273: {
                                                sum = 0.0f64;
                                                'port_c_scope_5275: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tnoA {
                                                        sum += *(*(*(*CGlobals::PDOS
                                                            .offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(ieg as isize))
                                                        .offset(i as isize);
                                                        i += 1;
                                                    }
                                                }
                                                'port_c_scope_5276: {
                                                    ie = iemin;
                                                    while ie <= iemax {
                                                        'port_c_scope_5280: {
                                                            xa = (eg - *DosE.offset(ie as isize))
                                                                / Dos_Gaussian;
                                                            *(*Dos.offset(spin as isize))
                                                                .offset(ie as isize) += sum
                                                                * exp(-xa * xa)
                                                                / (Dos_Gaussian * pi2);
                                                        }
                                                        ie += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ieg += 1;
                                }
                            }
                        }
                        GA_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    factor = 1.0f64 / eV2Hartree;
    'port_c_scope_4753: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_4946: {
                'port_c_scope_4947: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_5201: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) =
                                *(*Dos.offset(spin as isize)).offset(ie as isize) * factor;
                        }
                        ie += 1;
                    }
                }
                h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                    - *DosE.offset(0 as ::core::ffi::c_int as isize))
                    / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                    * eV2Hartree;
                sw = 2 as ::core::ffi::c_int;
                if sw == 1 as ::core::ffi::c_int {
                    'port_c_scope_4952: {
                        'port_c_scope_5081: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_5085: {
                                    s1 = 0.0f64;
                                    'port_c_scope_5087: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_5132: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 1;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (0.5f64
                                        * (*(*Dos.offset(spin as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        + s1)
                                        * h;
                                }
                                q += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_4953: {
                        'port_c_scope_4954: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_4958: {
                                    s1 = 0.0f64;
                                    s2 = 0.0f64;
                                    'port_c_scope_4961: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_5044: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    'port_c_scope_4962: {
                                        ie = 2 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_5018: {
                                                s2 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (*(*Dos.offset(spin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        + 4.0f64 * s1
                                        + 2.0f64 * s2
                                        + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        * h
                                        / 3.0f64;
                                }
                                q += 1;
                            }
                        }
                    }
                }
            }
            spin += 1;
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_4811: {
            'port_c_scope_4873: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_4877: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            -*(*Dos.offset(1 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                        );
                    }
                    ie += 1;
                }
            }
        }
    } else {
        'port_c_scope_4812: {
            'port_c_scope_4813: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_4817: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize)
                                * 2.0f64,
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize)
                                * 2.0f64,
                        );
                    }
                    ie += 1;
                }
            }
        }
    }
    if !fp_Dos.is_null() {
        fclose(fp_Dos);
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_4757: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_4769: {
                free(*Dos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Dos_NEGF(
    mut basename: *mut ::core::ffi::c_char,
    mut extension: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
) {
    let mut pi2: ::core::ffi::c_double = 0.;
    let mut iewidth: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut eg: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut xa: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut wval: ::core::ffi::c_double = 0.;
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    printf(
        b"<Dos_%s> start\n\0" as *const u8 as *const ::core::ffi::c_char,
        extension,
    );
    if strlen(basename) == 0 as size_t {
        'port_c_scope_6534: {
            sprintf(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"DOS.%s\0" as *const u8 as *const ::core::ffi::c_char,
                extension,
            );
        }
    } else {
        'port_c_scope_6535: {
            sprintf(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"%s.DOS.%s\0" as *const u8 as *const ::core::ffi::c_char,
                basename,
                extension,
            );
        }
    }
    fp_Dos = fopen(
        &raw mut file_Dos as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_Dos == NULL.cast() {
        'port_c_scope_6508: {
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_Dos as *mut ::core::ffi::c_char,
            );
            return;
        }
    }
    printf(
        b"<Dos_%s> make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        extension,
        &raw mut file_Dos as *mut ::core::ffi::c_char,
    );
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 2 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_5795: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_6418: {
                *DosE.offset(ie as isize) = *(*(*(*(*EIGEN
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(ie as isize);
            }
            ie += 1;
        }
    }
    'port_c_scope_5796: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_6381: {
                'port_c_scope_6382: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_6386: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) = 0.0f64;
                        }
                        ie += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_5797: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_5990: {
                'port_c_scope_5991: {
                    ieg = 0 as ::core::ffi::c_int;
                    while ieg < neg {
                        'port_c_scope_6245: {
                            i = 0 as ::core::ffi::c_int;
                            j = 0 as ::core::ffi::c_int;
                            k = 0 as ::core::ffi::c_int;
                            wval = 0.0f64;
                            'port_c_scope_6250: {
                                GA_AN = 0 as ::core::ffi::c_int;
                                while GA_AN < atomnum {
                                    'port_c_scope_6271: {
                                        wanA = *WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                        'port_c_scope_6274: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1 < tnoA {
                                                'port_c_scope_6278: {
                                                    wval += *(*(*(*(*(*(*ev
                                                        .offset(spin as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(ieg as isize);
                                                }
                                                i1 += 1;
                                            }
                                        }
                                    }
                                    GA_AN += 1;
                                }
                            }
                            *(*Dos.offset(spin as isize)).offset(ieg as isize) = wval / eV2Hartree;
                        }
                        ieg += 1;
                    }
                }
                h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                    - *DosE.offset(0 as ::core::ffi::c_int as isize))
                    / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                    * eV2Hartree;
                sw = 2 as ::core::ffi::c_int;
                if sw == 1 as ::core::ffi::c_int {
                    'port_c_scope_5996: {
                        'port_c_scope_6125: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_6129: {
                                    s1 = 0.0f64;
                                    'port_c_scope_6131: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_6176: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 1;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (0.5f64
                                        * (*(*Dos.offset(spin as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        + s1)
                                        * h;
                                }
                                q += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_5997: {
                        'port_c_scope_5998: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_6002: {
                                    s1 = 0.0f64;
                                    s2 = 0.0f64;
                                    'port_c_scope_6005: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_6088: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    'port_c_scope_6006: {
                                        ie = 2 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_6062: {
                                                s2 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (*(*Dos.offset(spin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        + 4.0f64 * s1
                                        + 2.0f64 * s2
                                        + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        * h
                                        / 3.0f64;
                                }
                                q += 1;
                            }
                        }
                    }
                }
            }
            spin += 1;
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_5855: {
            'port_c_scope_5917: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_5921: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            -*(*Dos.offset(1 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                        );
                    }
                    ie += 1;
                }
            }
        }
    } else {
        'port_c_scope_5856: {
            'port_c_scope_5857: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_5861: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize)
                                * 2.0f64,
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize)
                                * 2.0f64,
                        );
                    }
                    ie += 1;
                }
            }
        }
    }
    if !fp_Dos.is_null() {
        fclose(fp_Dos);
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_5801: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_5813: {
                free(*Dos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Dos_Tetrahedron(
    mut basename: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut i_in: ::core::ffi::c_int = 0;
    let mut j_in: ::core::ffi::c_int = 0;
    let mut k_in: ::core::ffi::c_int = 0;
    let mut ic: ::core::ffi::c_int = 0;
    let mut itetra: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut result: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut wval: ::core::ffi::c_double = 0.;
    let mut cell_e: [::core::ffi::c_double; 8] = [0.; 8];
    let mut tetra_e: [::core::ffi::c_double; 4] = [0.; 4];
    static mut tetra_id: [[::core::ffi::c_int; 4]; 6] = [
        [
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
        ],
        [
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
        ],
        [
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
        ],
        [
            0 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            4 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
        ],
        [
            2 as ::core::ffi::c_int,
            4 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            6 as ::core::ffi::c_int,
        ],
        [
            2 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            6 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
        ],
    ];
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    printf(b"<Dos_Tetrahedron> start\n\0" as *const u8 as *const ::core::ffi::c_char);
    if strlen(basename) == 0 as size_t {
        'port_c_scope_7820: {
            strcpy(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"DOS.Tetrahedron\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    } else {
        'port_c_scope_7821: {
            sprintf(
                &raw mut file_Dos as *mut ::core::ffi::c_char,
                b"%s.DOS.Tetrahedron\0" as *const u8 as *const ::core::ffi::c_char,
                basename,
            );
        }
    }
    fp_Dos = fopen(
        &raw mut file_Dos as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp_Dos == NULL.cast() {
        'port_c_scope_7794: {
            #[cfg(xt3)]
            crate::OpticalConductivityMain::setvbuf(
                fp_Dos.cast(),
                fp_buf.as_mut_ptr(),
                crate::OpticalConductivityMain::_IOFBF,
                fp_bsize as size_t,
            );
            printf(
                b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_Dos as *mut ::core::ffi::c_char,
            );
            return;
        }
    }
    printf(
        b"<Dos_Tetrahedron> make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut file_Dos as *mut ::core::ffi::c_char,
    );
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 2 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_6624: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_7704: {
                *DosE.offset(ie as isize) = Dos_emin
                    + (Dos_emax - Dos_emin) * ie as ::core::ffi::c_double
                        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_6625: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_7667: {
                'port_c_scope_7668: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_7672: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) = 0.0f64;
                        }
                        ie += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_6626: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_7143: {
                'port_c_scope_7144: {
                    ieg = 0 as ::core::ffi::c_int;
                    while ieg < neg {
                        'port_c_scope_7148: {
                            'port_c_scope_7149: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= knum_i - 1 as ::core::ffi::c_int {
                                    'port_c_scope_7153: {
                                        'port_c_scope_7154: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j <= knum_j - 1 as ::core::ffi::c_int {
                                                'port_c_scope_7158: {
                                                    'port_c_scope_7159: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k <= knum_k - 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_7163: {
                                                                wval = 0.0f64;
                                                                'port_c_scope_7165: {
                                                                    GA_AN = 0 as ::core::ffi::c_int;
                                                                    while GA_AN < atomnum {
                                                                        'port_c_scope_7535: {
                                                                            wanA = *WhatSpecies
                                                                                .offset(
                                                                                    GA_AN as isize,
                                                                                );
                                                                            tnoA = *Spe_Total_CNO
                                                                                .offset(
                                                                                    wanA as isize,
                                                                                );
                                                                            'port_c_scope_7538: {
                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                while i1 < tnoA {
                                                                                    'port_c_scope_7542: {
                                                                                        wval
                                                                                            += *(*(*(*(*(*(*ev.offset(spin as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(GA_AN as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset(ieg as isize);
                                                                                    }
                                                                                    i1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        GA_AN += 1;
                                                                    }
                                                                }
                                                                'port_c_scope_7166: {
                                                                    i_in = 0 as ::core::ffi::c_int;
                                                                    while i_in
                                                                        < 2 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_7434: {
                                                                            'port_c_scope_7435: {
                                                                                j_in = 0 as ::core::ffi::c_int;
                                                                                while j_in < 2 as ::core::ffi::c_int {
                                                                                    'port_c_scope_7439: {
                                                                                        'port_c_scope_7440: {
                                                                                            k_in = 0 as ::core::ffi::c_int;
                                                                                            while k_in < 2 as ::core::ffi::c_int {
                                                                                                'port_c_scope_7444: {
                                                                                                    cell_e[(i_in * 4 as ::core::ffi::c_int
                                                                                                        + j_in * 2 as ::core::ffi::c_int + k_in) as usize] = *(*(*(*(*EIGEN
                                                                                                        .offset(spin as isize))
                                                                                                        .offset(((i + i_in) % knum_i) as isize))
                                                                                                        .offset(((j + j_in) % knum_j) as isize))
                                                                                                        .offset(((k + k_in) % knum_k) as isize))
                                                                                                        .offset(ieg as isize);
                                                                                                }
                                                                                                k_in += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    j_in += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        i_in += 1;
                                                                    }
                                                                }
                                                                'port_c_scope_7167: {
                                                                    itetra =
                                                                        0 as ::core::ffi::c_int;
                                                                    while itetra
                                                                        < 6 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_7171: {
                                                                            'port_c_scope_7172: {
                                                                                ic = 0 as ::core::ffi::c_int;
                                                                                while ic < 4 as ::core::ffi::c_int {
                                                                                    'port_c_scope_7349: {
                                                                                        tetra_e[ic as usize] = cell_e[tetra_id[itetra
                                                                                            as usize][ic as usize] as usize];
                                                                                    }
                                                                                    ic += 1;
                                                                                }
                                                                            }
                                                                            OrderE0(
                                                                                &raw mut tetra_e as *mut ::core::ffi::c_double,
                                                                                4 as ::core::ffi::c_int,
                                                                            );
                                                                            x = (tetra_e[0 as ::core::ffi::c_int as usize] - Dos_emin)
                                                                                / (Dos_emax - Dos_emin)
                                                                                * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                                - 1.0f64;
                                                                            iemin = x as ::core::ffi::c_int;
                                                                            x = (tetra_e[3 as ::core::ffi::c_int as usize] - Dos_emin)
                                                                                / (Dos_emax - Dos_emin)
                                                                                * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                                + 1.0f64;
                                                                            iemax = x as ::core::ffi::c_int;
                                                                            if iemin < 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_7266: {
                                                                                    iemin = 0 as ::core::ffi::c_int;
                                                                                }
                                                                            }
                                                                            if iemax >= Dos_N {
                                                                                'port_c_scope_7253: {
                                                                                    iemax = Dos_N - 1 as ::core::ffi::c_int;
                                                                                }
                                                                            }
                                                                            if 0 as ::core::ffi::c_int <= iemin && iemin < Dos_N
                                                                                && 0 as ::core::ffi::c_int <= iemax && iemax < Dos_N
                                                                            {
                                                                                'port_c_scope_7182: {
                                                                                    'port_c_scope_7183: {
                                                                                        ie = iemin;
                                                                                        while ie <= iemax {
                                                                                            'port_c_scope_7187: {
                                                                                                ATM_Dos(
                                                                                                    &raw mut tetra_e as *mut ::core::ffi::c_double,
                                                                                                    DosE.offset(ie as isize) as *mut ::core::ffi::c_double,
                                                                                                    &raw mut result,
                                                                                                );
                                                                                                *(*Dos.offset(spin as isize)).offset(ie as isize)
                                                                                                    += wval * result;
                                                                                            }
                                                                                            ie += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                        itetra += 1;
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
                        }
                        ieg += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    factor = 1.0f64
        / (eV2Hartree
            * knum_i as ::core::ffi::c_double
            * knum_j as ::core::ffi::c_double
            * knum_k as ::core::ffi::c_double
            * 6 as ::core::ffi::c_int as ::core::ffi::c_double);
    'port_c_scope_6628: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_6821: {
                'port_c_scope_6822: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_7076: {
                            *(*Dos.offset(spin as isize)).offset(ie as isize) =
                                *(*Dos.offset(spin as isize)).offset(ie as isize) * factor;
                        }
                        ie += 1;
                    }
                }
                h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                    - *DosE.offset(0 as ::core::ffi::c_int as isize))
                    / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                    * eV2Hartree;
                sw = 2 as ::core::ffi::c_int;
                if sw == 1 as ::core::ffi::c_int {
                    'port_c_scope_6827: {
                        'port_c_scope_6956: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_6960: {
                                    s1 = 0.0f64;
                                    'port_c_scope_6962: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_7007: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 1;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (0.5f64
                                        * (*(*Dos.offset(spin as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        + s1)
                                        * h;
                                }
                                q += 1;
                            }
                        }
                    }
                } else {
                    'port_c_scope_6828: {
                        'port_c_scope_6829: {
                            q = 0 as ::core::ffi::c_int;
                            while q < Dos_N {
                                'port_c_scope_6833: {
                                    s1 = 0.0f64;
                                    s2 = 0.0f64;
                                    'port_c_scope_6836: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_6919: {
                                                s1 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    'port_c_scope_6837: {
                                        ie = 2 as ::core::ffi::c_int;
                                        while ie < q {
                                            'port_c_scope_6893: {
                                                s2 += *(*Dos.offset(spin as isize))
                                                    .offset(ie as isize);
                                            }
                                            ie += 2 as ::core::ffi::c_int;
                                        }
                                    }
                                    *ssum
                                        .as_mut_ptr()
                                        .offset(spin as isize * vla_0 as isize)
                                        .offset(q as isize) = (*(*Dos.offset(spin as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        + 4.0f64 * s1
                                        + 2.0f64 * s2
                                        + *(*Dos.offset(spin as isize)).offset(q as isize))
                                        * h
                                        / 3.0f64;
                                }
                                q += 1;
                            }
                        }
                    }
                }
            }
            spin += 1;
        }
    }
    if SpinP_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_6686: {
            'port_c_scope_6748: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_6752: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            -*(*Dos.offset(1 as ::core::ffi::c_int as isize)).offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                            *ssum
                                .as_mut_ptr()
                                .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize),
                        );
                    }
                    ie += 1;
                }
            }
        }
    } else {
        'port_c_scope_6687: {
            'port_c_scope_6688: {
                ie = 0 as ::core::ffi::c_int;
                while ie < Dos_N {
                    'port_c_scope_6692: {
                        fprintf(
                            fp_Dos,
                            b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *DosE.offset(ie as isize) * eV2Hartree,
                            *(*Dos.offset(0 as ::core::ffi::c_int as isize)).offset(ie as isize)
                                * 2.0f64,
                            *ssum
                                .as_mut_ptr()
                                .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                .offset(ie as isize)
                                * 2.0f64,
                        );
                    }
                    ie += 1;
                }
            }
        }
    }
    if !fp_Dos.is_null() {
        fclose(fp_Dos);
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_6632: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_6644: {
                free(*Dos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Spectra_Gaussian(
    mut pdos_n: ::core::ffi::c_int,
    mut pdos_atoms: *mut ::core::ffi::c_int,
    mut basename: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut Dos_Gaussian: ::core::ffi::c_double,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut MaxL: ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut Spe_Num_Relation: *mut *mut ::core::ffi::c_int,
) {
    let mut Max_tnoA: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut eg: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut rval: ::core::ffi::c_double = 0.;
    let mut xa: ::core::ffi::c_double = 0.;
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut pi2: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut iewidth: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut iatom: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut LM: ::core::ffi::c_int = 0;
    static mut Lname: [*mut ::core::ffi::c_char; 5] = [
        b"s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"p\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"f\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"g\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut dossum: [::core::ffi::c_double; 2] = [0.; 2];
    let mut MulP: [::core::ffi::c_double; 5] = [0.; 5];
    let mut dE: ::core::ffi::c_double = 0.;
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    static mut extension: *mut ::core::ffi::c_char =
        b"PDOS.Gaussian\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    let vla_1 = 2 as ::core::ffi::c_int as usize;
    let vla_2 = Dos_N as usize;
    let mut Doss: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla_1 * vla_2);
    printf(b"<Spectra_Gaussian> start\n\0" as *const u8 as *const ::core::ffi::c_char);
    pi2 = sqrt(PI);
    iewidth = (Dos_Gaussian * 3.0f64 / (Dos_emax - Dos_emin)
        * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        + 3 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    Max_tnoA = 0 as ::core::ffi::c_int;
    'port_c_scope_7903: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum {
            'port_c_scope_10234: {
                wanA = *WhatSpecies.offset(i as isize);
                if Max_tnoA < *Spe_Total_CNO.offset(wanA as isize) {
                    Max_tnoA = *Spe_Total_CNO.offset(wanA as isize);
                }
            }
            i += 1;
        }
    }
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 4 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = atomnum;
    i_Dos[2 as ::core::ffi::c_int as usize] = Max_tnoA;
    i_Dos[3 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_7911: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_10136: {
                *DosE.offset(ie as isize) = Dos_emin
                    + (Dos_emax - Dos_emin) * ie as ::core::ffi::c_double
                        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_7912: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_10044: {
                'port_c_scope_10045: {
                    GA_AN = 0 as ::core::ffi::c_int;
                    while GA_AN < atomnum {
                        'port_c_scope_10049: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_10052: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                    'port_c_scope_10056: {
                                        'port_c_scope_10057: {
                                            ie = 0 as ::core::ffi::c_int;
                                            while ie < Dos_N {
                                                'port_c_scope_10061: {
                                                    *(*(*(*Dos.offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(ie as isize) = 0.0f64;
                                                }
                                                ie += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        GA_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    factor = 1.0f64 / (knum_i * knum_j * knum_k) as ::core::ffi::c_double;
    'port_c_scope_7914: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_9680: {
                'port_c_scope_9681: {
                    i = 0 as ::core::ffi::c_int;
                    while i <= knum_i - 1 as ::core::ffi::c_int {
                        'port_c_scope_9685: {
                            'port_c_scope_9686: {
                                j = 0 as ::core::ffi::c_int;
                                while j <= knum_j - 1 as ::core::ffi::c_int {
                                    'port_c_scope_9690: {
                                        'port_c_scope_9691: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k <= knum_k - 1 as ::core::ffi::c_int {
                                                'port_c_scope_9695: {
                                                    'port_c_scope_9696: {
                                                        ieg = 0 as ::core::ffi::c_int;
                                                        while ieg < neg {
                                                            'port_c_scope_9700: {
                                                                eg = *(*(*(*(*EIGEN
                                                                    .offset(spin as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(ieg as isize);
                                                                x = (eg - Dos_emin)
                                                                    / (Dos_emax - Dos_emin)
                                                                    * (Dos_N
                                                                        - 1 as ::core::ffi::c_int)
                                                                        as ::core::ffi::c_double;
                                                                iecenter = x as ::core::ffi::c_int;
                                                                iemin = iecenter - iewidth;
                                                                iemax = iecenter + iewidth;
                                                                if iemin < 0 as ::core::ffi::c_int {
                                                                    iemin = 0 as ::core::ffi::c_int;
                                                                }
                                                                if iemax >= Dos_N {
                                                                    iemax = Dos_N
                                                                        - 1 as ::core::ffi::c_int;
                                                                }
                                                                'port_c_scope_9708: {
                                                                    GA_AN = 0 as ::core::ffi::c_int;
                                                                    while GA_AN < atomnum {
                                                                        'port_c_scope_9712: {
                                                                            wanA = *WhatSpecies
                                                                                .offset(
                                                                                    GA_AN as isize,
                                                                                );
                                                                            tnoA = *Spe_Total_CNO
                                                                                .offset(
                                                                                    wanA as isize,
                                                                                );
                                                                            'port_c_scope_9715: {
                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                                                                    'port_c_scope_9719: {
                                                                                        rval = *(*(*(*(*(*(*ev.offset(spin as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(GA_AN as isize))
                                                                                            .offset(i1 as isize))
                                                                                            .offset(ieg as isize);
                                                                                        if 0 as ::core::ffi::c_int <= iemin && iemin < Dos_N
                                                                                            && 0 as ::core::ffi::c_int <= iemax && iemax < Dos_N
                                                                                        {
                                                                                            'port_c_scope_9723: {
                                                                                                'port_c_scope_9724: {
                                                                                                    ie = iemin;
                                                                                                    while ie <= iemax {
                                                                                                        'port_c_scope_9728: {
                                                                                                            xa = (eg - *DosE.offset(ie as isize)) / Dos_Gaussian;
                                                                                                            *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                .offset(i1 as isize))
                                                                                                                .offset(ie as isize)
                                                                                                                += factor * rval * exp(-xa * xa)
                                                                                                                    / (Dos_Gaussian * pi2 * eV2Hartree);
                                                                                                        }
                                                                                                        ie += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    i1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        GA_AN += 1;
                                                                    }
                                                                }
                                                            }
                                                            ieg += 1;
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
            }
            spin += 1;
        }
    }
    'port_c_scope_7915: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_8800: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_8804: {
                    L = 0 as ::core::ffi::c_int;
                    while L <= MaxL {
                        'port_c_scope_8808: {
                            if *(*Spe_Num_CBasis.offset(wanA as isize)).offset(L as isize)
                                > 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_8811: {
                                    'port_c_scope_8812: {
                                        M = 0 as ::core::ffi::c_int;
                                        while M < 2 as ::core::ffi::c_int * L
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_8816: {
                                                LM = 100 as ::core::ffi::c_int * L
                                                    + M
                                                    + 1 as ::core::ffi::c_int;
                                                sprintf(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"%s.%s.atom%d.%s%d\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    basename,
                                                    extension,
                                                    *pdos_atoms.offset(iatom as isize),
                                                    Lname[L as usize],
                                                    M + 1 as ::core::ffi::c_int,
                                                );
                                                fp_Dos = fopen(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"w\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp_Dos == NULL.cast() {
                                                    'port_c_scope_8830: {
                                                        #[cfg(xt3)]
                                                        crate::OpticalConductivityMain::setvbuf(
                                                            fp_Dos.cast(),
                                                            fp_buf.as_mut_ptr(),
                                                            crate::OpticalConductivityMain::_IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        printf(
                                                            b"cannot open %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                } else {
                                                    'port_c_scope_8831: {
                                                        printf(
                                                            b"make %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        h = (*DosE.offset(
                                                            (Dos_N - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) - *DosE.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )) / (Dos_N - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                            * eV2Hartree;
                                                        sw = 2 as ::core::ffi::c_int;
                                                        'port_c_scope_8835: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_9460: {
                                                                    'port_c_scope_9461: {
                                                                        ie =
                                                                            1 as ::core::ffi::c_int;
                                                                        while ie < Dos_N {
                                                                            'port_c_scope_9465: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize) = 0.0f64;
                                                                            }
                                                                            ie += 1;
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_8836: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_9028: {
                                                                    if sw == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_9031: {
                                                                            'port_c_scope_9293: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_9297: {
                                                                                        s1 = 0.0f64;
                                                                                        'port_c_scope_9299: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_9344: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_9346: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_9363: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_9366: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 1;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (0.5f64
                                                                                            * (*Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                + *Doss
                                                                                                    .as_mut_ptr()
                                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                                    .offset(q as isize)) + s1) * h;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_9032: {
                                                                            'port_c_scope_9033: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_9037: {
                                                                                        s1 = 0.0f64;
                                                                                        s2 = 0.0f64;
                                                                                        'port_c_scope_9040: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_9187: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_9189: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_9206: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_9209: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_9041: {
                                                                                            ie = 2 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_9092: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_9094: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_9111: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_9114: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s2
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (*Doss
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                            .offset(0 as ::core::ffi::c_int as isize) + 4.0f64 * s1
                                                                                            + 2.0f64 * s2
                                                                                            + *Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(q as isize)) * h / 3.0f64;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_8837: {
                                                            ie = 0 as ::core::ffi::c_int;
                                                            while ie < Dos_N {
                                                                'port_c_scope_8841: {
                                                                    'port_c_scope_8842: {
                                                                        spin =
                                                                            0 as ::core::ffi::c_int;
                                                                        while spin <= SpinP_switch {
                                                                            dossum[spin as usize] =
                                                                                0.0f64;
                                                                            spin += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_8843: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_8935: {
                                                                                if LM
                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                        .offset(i1 as isize)
                                                                                {
                                                                                    'port_c_scope_8938: {
                                                                                        'port_c_scope_8939: {
                                                                                            spin = 0 as ::core::ffi::c_int;
                                                                                            while spin <= SpinP_switch {
                                                                                                'port_c_scope_8943: {
                                                                                                    dossum[spin as usize]
                                                                                                        += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                            .offset(i1 as isize))
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                spin += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    if SpinP_switch
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_8846: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize],
                                                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                            );
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_8847: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize) * 2.0f64,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                                if !fp_Dos.is_null() {
                                                    fclose(fp_Dos);
                                                }
                                            }
                                            M += 1;
                                        }
                                    }
                                }
                            }
                        }
                        L += 1;
                    }
                }
            }
            iatom += 1;
        }
    }
    'port_c_scope_7916: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_8033: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                sprintf(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"%s.%s.atom%d\0" as *const u8 as *const ::core::ffi::c_char,
                    basename,
                    extension,
                    *pdos_atoms.offset(iatom as isize),
                );
                fp_Dos = fopen(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp_Dos == NULL.cast() {
                    'port_c_scope_8050: {
                        #[cfg(xt3)]
                        crate::OpticalConductivityMain::setvbuf(
                            fp_Dos.cast(),
                            fp_buf.as_mut_ptr(),
                            crate::OpticalConductivityMain::_IOFBF,
                            fp_bsize as size_t,
                        );
                        printf(
                            b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    'port_c_scope_8051: {
                        printf(
                            b"make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                        h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                            - *DosE.offset(0 as ::core::ffi::c_int as isize))
                            / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * eV2Hartree;
                        sw = 2 as ::core::ffi::c_int;
                        'port_c_scope_8055: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_8644: {
                                    'port_c_scope_8645: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < Dos_N {
                                            'port_c_scope_8649: {
                                                *Doss
                                                    .as_mut_ptr()
                                                    .offset(spin as isize * vla_2 as isize)
                                                    .offset(ie as isize) = 0.0f64;
                                            }
                                            ie += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_8056: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_8245: {
                                    if sw == 1 as ::core::ffi::c_int {
                                        'port_c_scope_8248: {
                                            'port_c_scope_8491: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_8495: {
                                                        s1 = 0.0f64;
                                                        'port_c_scope_8497: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_8542: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_8544: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_8561: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (0.5f64
                                                            * (*Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                + *Doss
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        spin as isize
                                                                            * vla_2 as isize,
                                                                    )
                                                                    .offset(q as isize))
                                                            + s1)
                                                            * h;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_8249: {
                                            'port_c_scope_8250: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_8254: {
                                                        s1 = 0.0f64;
                                                        s2 = 0.0f64;
                                                        'port_c_scope_8257: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_8400: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_8402: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_8419: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        'port_c_scope_8258: {
                                                            ie = 2 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_8320: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_8322: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_8339: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s2 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (*Doss
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_2 as isize)
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                            + 4.0f64 * s1
                                                            + 2.0f64 * s2
                                                            + *Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(q as isize))
                                                            * h
                                                            / 3.0f64;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_8057: {
                            ie = 0 as ::core::ffi::c_int;
                            while ie < Dos_N {
                                'port_c_scope_8061: {
                                    'port_c_scope_8062: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= SpinP_switch {
                                            dossum[spin as usize] = 0.0f64;
                                            spin += 1;
                                        }
                                    }
                                    'port_c_scope_8063: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < tnoA {
                                            'port_c_scope_8165: {
                                                'port_c_scope_8166: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= SpinP_switch {
                                                        dossum[spin as usize] += *(*(*(*Dos
                                                            .offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(ie as isize);
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    if SpinP_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_8066: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize],
                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        1 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                            );
                                        }
                                    } else {
                                        'port_c_scope_8067: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize)
                                                    * 2.0f64,
                                            );
                                        }
                                    }
                                }
                                ie += 1;
                            }
                        }
                    }
                }
                if !fp_Dos.is_null() {
                    fclose(fp_Dos);
                }
            }
            iatom += 1;
        }
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_7918: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_7930: {
                'port_c_scope_7931: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i_Dos[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_7947: {
                            'port_c_scope_7948: {
                                k = 0 as ::core::ffi::c_int;
                                while k < i_Dos[2 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_7968: {
                                        free(
                                            *(*(*Dos.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            free(*(*Dos.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*Dos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn SpectraDC_Gaussian(
    mut pdos_n: ::core::ffi::c_int,
    mut pdos_atoms: *mut ::core::ffi::c_int,
    mut basename: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut Dos_Gaussian: ::core::ffi::c_double,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut MaxL: ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut Spe_Num_Relation: *mut *mut ::core::ffi::c_int,
) {
    let mut Max_tnoA: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut eg: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut rval: ::core::ffi::c_double = 0.;
    let mut xa: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut pi2: ::core::ffi::c_double = 0.;
    let mut iewidth: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut iatom: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut LM: ::core::ffi::c_int = 0;
    static mut Lname: [*mut ::core::ffi::c_char; 5] = [
        b"s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"p\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"f\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"g\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut dossum: [::core::ffi::c_double; 2] = [0.; 2];
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    static mut extension: *mut ::core::ffi::c_char =
        b"PDOS.Gaussian\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    let vla_1 = 2 as ::core::ffi::c_int as usize;
    let vla_2 = Dos_N as usize;
    let mut Doss: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla_1 * vla_2);
    printf(b"<Spectra_Gaussian> start\n\0" as *const u8 as *const ::core::ffi::c_char);
    pi2 = sqrt(PI);
    iewidth = (Dos_Gaussian * 3.0f64 / (Dos_emax - Dos_emin)
        * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
        + 3 as ::core::ffi::c_int as ::core::ffi::c_double) as ::core::ffi::c_int;
    Max_tnoA = 0 as ::core::ffi::c_int;
    'port_c_scope_10361: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum {
            'port_c_scope_12662: {
                wanA = *WhatSpecies.offset(i as isize);
                if Max_tnoA < *Spe_Total_CNO.offset(wanA as isize) {
                    Max_tnoA = *Spe_Total_CNO.offset(wanA as isize);
                }
            }
            i += 1;
        }
    }
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    Dos = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_10364: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_12477: {
                let fresh0 = &raw mut *Dos.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(pdos_n as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_12479: {
                    iatom = 0 as ::core::ffi::c_int;
                    while iatom < pdos_n {
                        'port_c_scope_12483: {
                            GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            let fresh1 =
                                &raw mut *(*Dos.offset(spin as isize)).offset(iatom as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tnoA as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_12488: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_12492: {
                                        let fresh2 = &raw mut *(*(*Dos.offset(spin as isize))
                                            .offset(iatom as isize))
                                        .offset(i as isize);
                                        *fresh2 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(Dos_N as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_12494: {
                                            ie = 0 as ::core::ffi::c_int;
                                            while ie < Dos_N {
                                                'port_c_scope_12498: {
                                                    *(*(*(*Dos.offset(spin as isize))
                                                        .offset(iatom as isize))
                                                    .offset(i as isize))
                                                    .offset(ie as isize) = 0.0f64;
                                                }
                                                ie += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        iatom += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_10365: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_12438: {
                *DosE.offset(ie as isize) = Dos_emin
                    + (Dos_emax - Dos_emin) * ie as ::core::ffi::c_double
                        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_10366: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_12144: {
                'port_c_scope_12145: {
                    iatom = 0 as ::core::ffi::c_int;
                    while iatom < pdos_n {
                        'port_c_scope_12149: {
                            GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_12153: {
                                ieg = 0 as ::core::ffi::c_int;
                                while ieg
                                    < *(*CGlobals::Msize1.offset(spin as isize))
                                        .offset(GA_AN as isize)
                                {
                                    'port_c_scope_12157: {
                                        eg = *(*(*CGlobals::EigenE.offset(spin as isize))
                                            .offset(GA_AN as isize))
                                        .offset(ieg as isize);
                                        x = (eg - Dos_emin) / (Dos_emax - Dos_emin)
                                            * (Dos_N - 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double;
                                        iecenter = x as ::core::ffi::c_int;
                                        iemin = iecenter - iewidth;
                                        iemax = iecenter + iewidth;
                                        if iemin < 0 as ::core::ffi::c_int {
                                            iemin = 0 as ::core::ffi::c_int;
                                        }
                                        if iemax >= Dos_N {
                                            iemax = Dos_N - 1 as ::core::ffi::c_int;
                                        }
                                        if 0 as ::core::ffi::c_int <= iemin
                                            && iemin < Dos_N
                                            && 0 as ::core::ffi::c_int <= iemax
                                            && iemax < Dos_N
                                        {
                                            'port_c_scope_12167: {
                                                'port_c_scope_12168: {
                                                    ie = iemin;
                                                    while ie <= iemax {
                                                        'port_c_scope_12172: {
                                                            xa = (eg - *DosE.offset(ie as isize))
                                                                / Dos_Gaussian;
                                                            tmp1 = exp(-xa * xa)
                                                                / (Dos_Gaussian * pi2 * eV2Hartree);
                                                            'port_c_scope_12175: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tnoA {
                                                                    'port_c_scope_12179: {
                                                                        *(*(*(*Dos.offset(spin as isize)).offset(iatom as isize))
                                                                            .offset(i as isize))
                                                                            .offset(ie as isize)
                                                                            += *(*(*(*CGlobals::PDOS.offset(spin as isize))
                                                                                .offset(GA_AN as isize))
                                                                                .offset(ieg as isize))
                                                                                .offset(i as isize) * tmp1;
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                        }
                                                        ie += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    ieg += 1;
                                }
                            }
                        }
                        iatom += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_10367: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_11266: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_11270: {
                    L = 0 as ::core::ffi::c_int;
                    while L <= MaxL {
                        'port_c_scope_11274: {
                            if *(*Spe_Num_CBasis.offset(wanA as isize)).offset(L as isize)
                                > 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_11277: {
                                    'port_c_scope_11278: {
                                        M = 0 as ::core::ffi::c_int;
                                        while M < 2 as ::core::ffi::c_int * L
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_11282: {
                                                LM = 100 as ::core::ffi::c_int * L
                                                    + M
                                                    + 1 as ::core::ffi::c_int;
                                                sprintf(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"%s.%s.atom%d.%s%d\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    basename,
                                                    extension,
                                                    *pdos_atoms.offset(iatom as isize),
                                                    Lname[L as usize],
                                                    M + 1 as ::core::ffi::c_int,
                                                );
                                                fp_Dos = fopen(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"w\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp_Dos == NULL.cast() {
                                                    'port_c_scope_11296: {
                                                        #[cfg(xt3)]
                                                        crate::OpticalConductivityMain::setvbuf(
                                                            fp_Dos.cast(),
                                                            fp_buf.as_mut_ptr(),
                                                            crate::OpticalConductivityMain::_IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        printf(
                                                            b"cannot open %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                } else {
                                                    'port_c_scope_11297: {
                                                        printf(
                                                            b"make %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        h = (*DosE.offset(
                                                            (Dos_N - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) - *DosE.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )) / (Dos_N - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                            * eV2Hartree;
                                                        sw = 2 as ::core::ffi::c_int;
                                                        'port_c_scope_11301: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_11925: {
                                                                    'port_c_scope_11926: {
                                                                        ie =
                                                                            1 as ::core::ffi::c_int;
                                                                        while ie < Dos_N {
                                                                            'port_c_scope_11930: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize) = 0.0f64;
                                                                            }
                                                                            ie += 1;
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_11302: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_11493: {
                                                                    if sw == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_11496: {
                                                                            'port_c_scope_11758: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_11762: {
                                                                                        s1 = 0.0f64;
                                                                                        'port_c_scope_11764: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_11809: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_11811: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_11828: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_11831: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 1;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (0.5f64
                                                                                            * (*Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                + *Doss
                                                                                                    .as_mut_ptr()
                                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                                    .offset(q as isize)) + s1) * h;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_11497: {
                                                                            'port_c_scope_11498: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_11502: {
                                                                                        s1 = 0.0f64;
                                                                                        s2 = 0.0f64;
                                                                                        'port_c_scope_11505: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_11652: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_11654: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_11671: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_11674: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_11506: {
                                                                                            ie = 2 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_11557: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_11559: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_11576: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_11579: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s2
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (*Doss
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                            .offset(0 as ::core::ffi::c_int as isize) + 4.0f64 * s1
                                                                                            + 2.0f64 * s2
                                                                                            + *Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(q as isize)) * h / 3.0f64;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_11303: {
                                                            ie = 0 as ::core::ffi::c_int;
                                                            while ie < Dos_N {
                                                                'port_c_scope_11307: {
                                                                    'port_c_scope_11308: {
                                                                        spin =
                                                                            0 as ::core::ffi::c_int;
                                                                        while spin <= SpinP_switch {
                                                                            dossum[spin as usize] =
                                                                                0.0f64;
                                                                            spin += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_11309: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_11401: {
                                                                                if LM
                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                        .offset(i1 as isize)
                                                                                {
                                                                                    'port_c_scope_11404: {
                                                                                        'port_c_scope_11405: {
                                                                                            spin = 0 as ::core::ffi::c_int;
                                                                                            while spin <= SpinP_switch {
                                                                                                dossum[spin as usize]
                                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(iatom as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(ie as isize);
                                                                                                spin += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    if SpinP_switch
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_11312: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize],
                                                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                            );
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_11313: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize) * 2.0f64,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                                if !fp_Dos.is_null() {
                                                    fclose(fp_Dos);
                                                }
                                            }
                                            M += 1;
                                        }
                                    }
                                }
                            }
                        }
                        L += 1;
                    }
                }
            }
            iatom += 1;
        }
    }
    'port_c_scope_10368: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_10507: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                sprintf(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"%s.%s.atom%d\0" as *const u8 as *const ::core::ffi::c_char,
                    basename,
                    extension,
                    *pdos_atoms.offset(iatom as isize),
                );
                fp_Dos = fopen(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp_Dos == NULL.cast() {
                    'port_c_scope_10524: {
                        #[cfg(xt3)]
                        crate::OpticalConductivityMain::setvbuf(
                            fp_Dos.cast(),
                            fp_buf.as_mut_ptr(),
                            crate::OpticalConductivityMain::_IOFBF,
                            fp_bsize as size_t,
                        );
                        printf(
                            b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    'port_c_scope_10525: {
                        printf(
                            b"make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                        h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                            - *DosE.offset(0 as ::core::ffi::c_int as isize))
                            / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * eV2Hartree;
                        sw = 2 as ::core::ffi::c_int;
                        'port_c_scope_10529: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_11114: {
                                    'port_c_scope_11115: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < Dos_N {
                                            'port_c_scope_11119: {
                                                *Doss
                                                    .as_mut_ptr()
                                                    .offset(spin as isize * vla_2 as isize)
                                                    .offset(ie as isize) = 0.0f64;
                                            }
                                            ie += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_10530: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_10715: {
                                    if sw == 1 as ::core::ffi::c_int {
                                        'port_c_scope_10718: {
                                            'port_c_scope_10961: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_10965: {
                                                        s1 = 0.0f64;
                                                        'port_c_scope_10967: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_11012: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_11014: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_11031: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (0.5f64
                                                            * (*Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                + *Doss
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        spin as isize
                                                                            * vla_2 as isize,
                                                                    )
                                                                    .offset(q as isize))
                                                            + s1)
                                                            * h;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_10719: {
                                            'port_c_scope_10720: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_10724: {
                                                        s1 = 0.0f64;
                                                        s2 = 0.0f64;
                                                        'port_c_scope_10727: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_10870: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_10872: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_10889: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        'port_c_scope_10728: {
                                                            ie = 2 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_10790: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_10792: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_10809: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s2 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (*Doss
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_2 as isize)
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                            + 4.0f64 * s1
                                                            + 2.0f64 * s2
                                                            + *Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(q as isize))
                                                            * h
                                                            / 3.0f64;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_10531: {
                            ie = 0 as ::core::ffi::c_int;
                            while ie < Dos_N {
                                'port_c_scope_10535: {
                                    'port_c_scope_10536: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= SpinP_switch {
                                            dossum[spin as usize] = 0.0f64;
                                            spin += 1;
                                        }
                                    }
                                    'port_c_scope_10537: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < tnoA {
                                            'port_c_scope_10638: {
                                                'port_c_scope_10639: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= SpinP_switch {
                                                        dossum[spin as usize] += *(*(*(*Dos
                                                            .offset(spin as isize))
                                                        .offset(iatom as isize))
                                                        .offset(i1 as isize))
                                                        .offset(ie as isize);
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    if SpinP_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_10540: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize],
                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        1 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                            );
                                        }
                                    } else {
                                        'port_c_scope_10541: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize)
                                                    * 2.0f64,
                                            );
                                        }
                                    }
                                }
                                ie += 1;
                            }
                        }
                    }
                }
                if !fp_Dos.is_null() {
                    fclose(fp_Dos);
                }
            }
            iatom += 1;
        }
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_10370: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_10382: {
                'port_c_scope_10383: {
                    iatom = 0 as ::core::ffi::c_int;
                    while iatom < pdos_n {
                        'port_c_scope_10399: {
                            GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_10403: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_10423: {
                                        free(
                                            *(*(*Dos.offset(spin as isize)).offset(iatom as isize))
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(*(*Dos.offset(spin as isize)).offset(iatom as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        iatom += 1;
                    }
                }
                free(*Dos.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Spectra_Tetrahedron(
    mut pdos_n: ::core::ffi::c_int,
    mut pdos_atoms: *mut ::core::ffi::c_int,
    mut basename: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut knum_i: ::core::ffi::c_int,
    mut knum_j: ::core::ffi::c_int,
    mut knum_k: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut MaxL: ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut Spe_Num_Relation: *mut *mut ::core::ffi::c_int,
) {
    let mut spin: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut i_in: ::core::ffi::c_int = 0;
    let mut j_in: ::core::ffi::c_int = 0;
    let mut k_in: ::core::ffi::c_int = 0;
    let mut ic: ::core::ffi::c_int = 0;
    let mut itetra: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut result: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut cell_e: [::core::ffi::c_double; 8] = [0.; 8];
    let mut tetra_e: [::core::ffi::c_double; 4] = [0.; 4];
    let mut tetra_a: [::core::ffi::c_double; 4] = [0.; 4];
    static mut tetra_id: [[::core::ffi::c_int; 4]; 6] = [
        [
            0 as ::core::ffi::c_int,
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
        ],
        [
            1 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
        ],
        [
            2 as ::core::ffi::c_int,
            3 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
        ],
        [
            0 as ::core::ffi::c_int,
            2 as ::core::ffi::c_int,
            4 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
        ],
        [
            2 as ::core::ffi::c_int,
            4 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            6 as ::core::ffi::c_int,
        ],
        [
            2 as ::core::ffi::c_int,
            5 as ::core::ffi::c_int,
            6 as ::core::ffi::c_int,
            7 as ::core::ffi::c_int,
        ],
    ];
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Max_tnoA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut iatom: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut LM: ::core::ffi::c_int = 0;
    static mut Lname: [*mut ::core::ffi::c_char; 5] = [
        b"s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"p\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"f\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"g\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut dossum: [::core::ffi::c_double; 2] = [0.; 2];
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut rval: ::core::ffi::c_double = 0.;
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut cell_a: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut N_cell_a: ::core::ffi::c_int = 0;
    let mut i_cell_a: [::core::ffi::c_int; 10] = [0; 10];
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    let vla_1 = 2 as ::core::ffi::c_int as usize;
    let vla_2 = Dos_N as usize;
    let mut Doss: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla_1 * vla_2);
    static mut extension: *mut ::core::ffi::c_char = b"PDOS.Tetrahedron\0" as *const u8
        as *const ::core::ffi::c_char
        as *mut ::core::ffi::c_char;
    printf(b"<Spectra_Tetrahedron> start\n\0" as *const u8 as *const ::core::ffi::c_char);
    // DosMain.c:1868-1887 encloses this open in #if 0 even under xt3.
    #[cfg(any())]
    {
        if strlen(basename) == 0 {
            strcpy(file_Dos.as_mut_ptr(), extension);
        } else {
            sprintf(
                file_Dos.as_mut_ptr(),
                c"%s.%s".as_ptr(),
                basename,
                extension,
            );
        }
        fp_Dos = fopen(file_Dos.as_ptr(), c"w".as_ptr());
        if fp_Dos == NULL.cast() {
            #[cfg(xt3)]
            crate::OpticalConductivityMain::setvbuf(
                fp_Dos.cast(),
                fp_buf.as_mut_ptr(),
                crate::OpticalConductivityMain::_IOFBF,
                fp_bsize as size_t,
            );
            printf(c"cannot open a file %s\n".as_ptr(), file_Dos.as_mut_ptr());
            return;
        }
        printf(
            c"<Spectra_Tetrahedron> make %s\n".as_ptr(),
            file_Dos.as_mut_ptr(),
        );
    }
    Max_tnoA = *Spe_Total_CNO.offset(0 as ::core::ffi::c_int as isize);
    'port_c_scope_12790: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum {
            'port_c_scope_15637: {
                wanA = *WhatSpecies.offset(i as isize);
                if Max_tnoA < *Spe_Total_CNO.offset(wanA as isize) {
                    Max_tnoA = *Spe_Total_CNO.offset(wanA as isize);
                }
            }
            i += 1;
        }
    }
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 4 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = atomnum;
    i_Dos[2 as ::core::ffi::c_int as usize] = Max_tnoA;
    i_Dos[3 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    N_cell_a = 3 as ::core::ffi::c_int;
    i_cell_a[0 as ::core::ffi::c_int as usize] = atomnum;
    i_cell_a[1 as ::core::ffi::c_int as usize] = Max_tnoA;
    i_cell_a[2 as ::core::ffi::c_int as usize] = 8 as ::core::ffi::c_int;
    cell_a = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_cell_a,
        &raw mut i_cell_a as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_12803: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_15502: {
                *DosE.offset(ie as isize) = Dos_emin
                    + (Dos_emax - Dos_emin) * ie as ::core::ffi::c_double
                        / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            }
            ie += 1;
        }
    }
    'port_c_scope_12804: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_15410: {
                'port_c_scope_15411: {
                    GA_AN = 0 as ::core::ffi::c_int;
                    while GA_AN < atomnum {
                        'port_c_scope_15415: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_15418: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                    'port_c_scope_15422: {
                                        'port_c_scope_15423: {
                                            ie = 0 as ::core::ffi::c_int;
                                            while ie < Dos_N {
                                                'port_c_scope_15427: {
                                                    *(*(*(*Dos.offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(ie as isize) = 0.0f64;
                                                }
                                                ie += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        GA_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_12805: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_14752: {
                'port_c_scope_14753: {
                    ieg = 0 as ::core::ffi::c_int;
                    while ieg < neg {
                        'port_c_scope_14757: {
                            'port_c_scope_14758: {
                                i = 0 as ::core::ffi::c_int;
                                while i <= knum_i - 1 as ::core::ffi::c_int {
                                    'port_c_scope_14762: {
                                        'port_c_scope_14763: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j <= knum_j - 1 as ::core::ffi::c_int {
                                                'port_c_scope_14767: {
                                                    'port_c_scope_14768: {
                                                        k = 0 as ::core::ffi::c_int;
                                                        while k <= knum_k - 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_14772: {
                                                                'port_c_scope_14773: {
                                                                    i_in = 0 as ::core::ffi::c_int;
                                                                    while i_in
                                                                        < 2 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_15132: {
                                                                            'port_c_scope_15133: {
                                                                                j_in = 0 as ::core::ffi::c_int;
                                                                                while j_in < 2 as ::core::ffi::c_int {
                                                                                    'port_c_scope_15137: {
                                                                                        'port_c_scope_15138: {
                                                                                            k_in = 0 as ::core::ffi::c_int;
                                                                                            while k_in < 2 as ::core::ffi::c_int {
                                                                                                'port_c_scope_15142: {
                                                                                                    cell_e[(i_in * 4 as ::core::ffi::c_int
                                                                                                        + j_in * 2 as ::core::ffi::c_int + k_in) as usize] = *(*(*(*(*EIGEN
                                                                                                        .offset(spin as isize))
                                                                                                        .offset(((i + i_in) % knum_i) as isize))
                                                                                                        .offset(((j + j_in) % knum_j) as isize))
                                                                                                        .offset(((k + k_in) % knum_k) as isize))
                                                                                                        .offset(ieg as isize);
                                                                                                    'port_c_scope_15144: {
                                                                                                        GA_AN = 0 as ::core::ffi::c_int;
                                                                                                        while GA_AN < atomnum {
                                                                                                            'port_c_scope_15148: {
                                                                                                                wanA = *WhatSpecies.offset(GA_AN as isize);
                                                                                                                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                                                                                'port_c_scope_15151: {
                                                                                                                    i1 = 0 as ::core::ffi::c_int;
                                                                                                                    while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                                                                                                        'port_c_scope_15155: {
                                                                                                                            rval = *(*(*(*(*(*(*ev.offset(spin as isize))
                                                                                                                                .offset(((i + i_in) % knum_i) as isize))
                                                                                                                                .offset(((j + j_in) % knum_j) as isize))
                                                                                                                                .offset(((k + k_in) % knum_k) as isize))
                                                                                                                                .offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ieg as isize);
                                                                                                                            *(*(*cell_a.offset(GA_AN as isize)).offset(i1 as isize))
                                                                                                                                .offset(
                                                                                                                                    (i_in * 4 as ::core::ffi::c_int
                                                                                                                                        + j_in * 2 as ::core::ffi::c_int + k_in) as isize,
                                                                                                                                ) = rval;
                                                                                                                        }
                                                                                                                        i1 += 1;
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            GA_AN += 1;
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                k_in += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    j_in += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        i_in += 1;
                                                                    }
                                                                }
                                                                'port_c_scope_14774: {
                                                                    GA_AN = 0 as ::core::ffi::c_int;
                                                                    while GA_AN < atomnum {
                                                                        'port_c_scope_14778: {
                                                                            wanA = *WhatSpecies
                                                                                .offset(
                                                                                    GA_AN as isize,
                                                                                );
                                                                            tnoA = *Spe_Total_CNO
                                                                                .offset(
                                                                                    wanA as isize,
                                                                                );
                                                                            'port_c_scope_14781: {
                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                                                                    'port_c_scope_14785: {
                                                                                        'port_c_scope_14786: {
                                                                                            itetra = 0 as ::core::ffi::c_int;
                                                                                            while itetra < 6 as ::core::ffi::c_int {
                                                                                                'port_c_scope_14790: {
                                                                                                    'port_c_scope_14791: {
                                                                                                        ic = 0 as ::core::ffi::c_int;
                                                                                                        while ic < 4 as ::core::ffi::c_int {
                                                                                                            'port_c_scope_14987: {
                                                                                                                tetra_e[ic as usize] = cell_e[tetra_id[itetra
                                                                                                                    as usize][ic as usize] as usize];
                                                                                                                tetra_a[ic as usize] = *(*(*cell_a.offset(GA_AN as isize))
                                                                                                                    .offset(i1 as isize))
                                                                                                                    .offset(tetra_id[itetra as usize][ic as usize] as isize);
                                                                                                            }
                                                                                                            ic += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    OrderE(
                                                                                                        &raw mut tetra_e as *mut ::core::ffi::c_double,
                                                                                                        &raw mut tetra_a as *mut ::core::ffi::c_double,
                                                                                                        4 as ::core::ffi::c_int,
                                                                                                    );
                                                                                                    'port_c_scope_14793: {
                                                                                                        ie = 0 as ::core::ffi::c_int;
                                                                                                        while ie < 4 as ::core::ffi::c_int {
                                                                                                            x = (tetra_e[0 as ::core::ffi::c_int as usize] - Dos_emin)
                                                                                                                / (Dos_emax - Dos_emin)
                                                                                                                * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                                                                - 1.0f64;
                                                                                                            ie += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    iemin = x as ::core::ffi::c_int;
                                                                                                    x = (tetra_e[3 as ::core::ffi::c_int as usize] - Dos_emin)
                                                                                                        / (Dos_emax - Dos_emin)
                                                                                                        * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                                                        + 1.0f64;
                                                                                                    iemax = x as ::core::ffi::c_int;
                                                                                                    if iemin < 0 as ::core::ffi::c_int {
                                                                                                        'port_c_scope_14891: {
                                                                                                            iemin = 0 as ::core::ffi::c_int;
                                                                                                        }
                                                                                                    }
                                                                                                    if iemax >= Dos_N {
                                                                                                        'port_c_scope_14878: {
                                                                                                            iemax = Dos_N - 1 as ::core::ffi::c_int;
                                                                                                        }
                                                                                                    }
                                                                                                    if 0 as ::core::ffi::c_int <= iemin && iemin < Dos_N
                                                                                                        && 0 as ::core::ffi::c_int <= iemax && iemax < Dos_N
                                                                                                    {
                                                                                                        'port_c_scope_14801: {
                                                                                                            'port_c_scope_14802: {
                                                                                                                ie = iemin;
                                                                                                                while ie <= iemax {
                                                                                                                    'port_c_scope_14806: {
                                                                                                                        ATM_Spectrum(
                                                                                                                            &raw mut tetra_e as *mut ::core::ffi::c_double,
                                                                                                                            &raw mut tetra_a as *mut ::core::ffi::c_double,
                                                                                                                            DosE.offset(ie as isize) as *mut ::core::ffi::c_double,
                                                                                                                            &raw mut result,
                                                                                                                        );
                                                                                                                        *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                            .offset(i1 as isize))
                                                                                                                            .offset(ie as isize) += result;
                                                                                                                    }
                                                                                                                    ie += 1;
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                    }
                                                                                                }
                                                                                                itetra += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    i1 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        GA_AN += 1;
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
                        }
                        ieg += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    factor = 1.0f64
        / (eV2Hartree
            * knum_i as ::core::ffi::c_double
            * knum_j as ::core::ffi::c_double
            * knum_k as ::core::ffi::c_double
            * 6 as ::core::ffi::c_int as ::core::ffi::c_double);
    'port_c_scope_12807: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_14617: {
                'port_c_scope_14618: {
                    GA_AN = 0 as ::core::ffi::c_int;
                    while GA_AN < atomnum {
                        'port_c_scope_14622: {
                            wanA = *WhatSpecies.offset(GA_AN as isize);
                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                            'port_c_scope_14625: {
                                i1 = 0 as ::core::ffi::c_int;
                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                    'port_c_scope_14629: {
                                        'port_c_scope_14630: {
                                            ie = 0 as ::core::ffi::c_int;
                                            while ie < Dos_N {
                                                'port_c_scope_14634: {
                                                    *(*(*(*Dos.offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(ie as isize) = *(*(*(*Dos
                                                        .offset(spin as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(ie as isize)
                                                        * factor;
                                                }
                                                ie += 1;
                                            }
                                        }
                                    }
                                    i1 += 1;
                                }
                            }
                        }
                        GA_AN += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_12808: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_13748: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_13752: {
                    L = 0 as ::core::ffi::c_int;
                    while L <= MaxL {
                        'port_c_scope_13756: {
                            if *(*Spe_Num_CBasis.offset(wanA as isize)).offset(L as isize)
                                > 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_13759: {
                                    'port_c_scope_13760: {
                                        M = 0 as ::core::ffi::c_int;
                                        while M < 2 as ::core::ffi::c_int * L
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_13764: {
                                                LM = 100 as ::core::ffi::c_int * L
                                                    + M
                                                    + 1 as ::core::ffi::c_int;
                                                sprintf(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"%s.%s.atom%d.%s%d\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    basename,
                                                    extension,
                                                    *pdos_atoms.offset(iatom as isize),
                                                    Lname[L as usize],
                                                    M + 1 as ::core::ffi::c_int,
                                                );
                                                fp_Dos = fopen(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"w\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp_Dos == NULL.cast() {
                                                    'port_c_scope_13769: {
                                                        #[cfg(xt3)]
                                                        crate::OpticalConductivityMain::setvbuf(
                                                            fp_Dos.cast(),
                                                            fp_buf.as_mut_ptr(),
                                                            crate::OpticalConductivityMain::_IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        printf(
                                                            b"cannot open %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                } else {
                                                    'port_c_scope_13770: {
                                                        printf(
                                                            b"make %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        h = (*DosE.offset(
                                                            (Dos_N - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) - *DosE.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )) / (Dos_N - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                            * eV2Hartree;
                                                        sw = 2 as ::core::ffi::c_int;
                                                        'port_c_scope_13774: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_14398: {
                                                                    'port_c_scope_14399: {
                                                                        ie =
                                                                            1 as ::core::ffi::c_int;
                                                                        while ie < Dos_N {
                                                                            'port_c_scope_14403: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize) = 0.0f64;
                                                                            }
                                                                            ie += 1;
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_13775: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_13966: {
                                                                    if sw == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_13969: {
                                                                            'port_c_scope_14231: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_14235: {
                                                                                        s1 = 0.0f64;
                                                                                        'port_c_scope_14237: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_14282: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_14284: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_14301: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_14304: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 1;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (0.5f64
                                                                                            * (*Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                + *Doss
                                                                                                    .as_mut_ptr()
                                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                                    .offset(q as isize)) + s1) * h;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_13970: {
                                                                            'port_c_scope_13971: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_13975: {
                                                                                        s1 = 0.0f64;
                                                                                        s2 = 0.0f64;
                                                                                        'port_c_scope_13978: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_14125: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_14127: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_14144: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_14147: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_13979: {
                                                                                            ie = 2 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_14030: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_14032: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_14049: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_14052: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s2
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (*Doss
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                            .offset(0 as ::core::ffi::c_int as isize) + 4.0f64 * s1
                                                                                            + 2.0f64 * s2
                                                                                            + *Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(q as isize)) * h / 3.0f64;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_13776: {
                                                            ie = 0 as ::core::ffi::c_int;
                                                            while ie < Dos_N {
                                                                'port_c_scope_13780: {
                                                                    'port_c_scope_13781: {
                                                                        spin =
                                                                            0 as ::core::ffi::c_int;
                                                                        while spin <= SpinP_switch {
                                                                            dossum[spin as usize] =
                                                                                0.0f64;
                                                                            spin += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_13782: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_13874: {
                                                                                if LM
                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                        .offset(i1 as isize)
                                                                                {
                                                                                    'port_c_scope_13877: {
                                                                                        'port_c_scope_13878: {
                                                                                            spin = 0 as ::core::ffi::c_int;
                                                                                            while spin <= SpinP_switch {
                                                                                                dossum[spin as usize]
                                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                        .offset(i1 as isize))
                                                                                                        .offset(ie as isize);
                                                                                                spin += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    if SpinP_switch
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_13785: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize],
                                                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                            );
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_13786: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize) * 2.0f64,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            M += 1;
                                        }
                                    }
                                }
                            }
                        }
                        L += 1;
                    }
                }
            }
            iatom += 1;
        }
    }
    'port_c_scope_12809: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_12994: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                sprintf(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"%s.%s.atom%d\0" as *const u8 as *const ::core::ffi::c_char,
                    basename,
                    extension,
                    *pdos_atoms.offset(iatom as isize),
                );
                fp_Dos = fopen(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp_Dos == NULL.cast() {
                    'port_c_scope_13001: {
                        #[cfg(xt3)]
                        crate::OpticalConductivityMain::setvbuf(
                            fp_Dos.cast(),
                            fp_buf.as_mut_ptr(),
                            crate::OpticalConductivityMain::_IOFBF,
                            fp_bsize as size_t,
                        );
                        printf(
                            b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    'port_c_scope_13002: {
                        printf(
                            b"make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                        h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                            - *DosE.offset(0 as ::core::ffi::c_int as isize))
                            / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * eV2Hartree;
                        sw = 2 as ::core::ffi::c_int;
                        'port_c_scope_13006: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_13594: {
                                    'port_c_scope_13595: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < Dos_N {
                                            'port_c_scope_13599: {
                                                *Doss
                                                    .as_mut_ptr()
                                                    .offset(spin as isize * vla_2 as isize)
                                                    .offset(ie as isize) = 0.0f64;
                                            }
                                            ie += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_13007: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_13195: {
                                    if sw == 1 as ::core::ffi::c_int {
                                        'port_c_scope_13198: {
                                            'port_c_scope_13441: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_13445: {
                                                        s1 = 0.0f64;
                                                        'port_c_scope_13447: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_13492: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_13494: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_13511: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (0.5f64
                                                            * (*Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                + *Doss
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        spin as isize
                                                                            * vla_2 as isize,
                                                                    )
                                                                    .offset(q as isize))
                                                            + s1)
                                                            * h;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_13199: {
                                            'port_c_scope_13200: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_13204: {
                                                        s1 = 0.0f64;
                                                        s2 = 0.0f64;
                                                        'port_c_scope_13207: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_13350: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_13352: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_13369: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        'port_c_scope_13208: {
                                                            ie = 2 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_13270: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_13272: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_13289: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s2 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (*Doss
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_2 as isize)
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                            + 4.0f64 * s1
                                                            + 2.0f64 * s2
                                                            + *Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(q as isize))
                                                            * h
                                                            / 3.0f64;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_13008: {
                            ie = 0 as ::core::ffi::c_int;
                            while ie < Dos_N {
                                'port_c_scope_13012: {
                                    'port_c_scope_13013: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= SpinP_switch {
                                            dossum[spin as usize] = 0.0f64;
                                            spin += 1;
                                        }
                                    }
                                    'port_c_scope_13014: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < tnoA {
                                            'port_c_scope_13116: {
                                                'port_c_scope_13117: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= SpinP_switch {
                                                        dossum[spin as usize] += *(*(*(*Dos
                                                            .offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(ie as isize);
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    if SpinP_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_13017: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize],
                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        1 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                            );
                                        }
                                    } else {
                                        'port_c_scope_13018: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize)
                                                    * 2.0f64,
                                            );
                                        }
                                    }
                                }
                                ie += 1;
                            }
                        }
                    }
                }
            }
            iatom += 1;
        }
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_12811: {
        spin = 0 as ::core::ffi::c_int;
        while spin < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_12892: {
                'port_c_scope_12893: {
                    iatom = 0 as ::core::ffi::c_int;
                    while iatom < i_Dos[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_12909: {
                            'port_c_scope_12910: {
                                i = 0 as ::core::ffi::c_int;
                                while i < i_Dos[2 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_12930: {
                                        free(
                                            *(*(*Dos.offset(spin as isize)).offset(iatom as isize))
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(*(*Dos.offset(spin as isize)).offset(iatom as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        iatom += 1;
                    }
                }
                free(*Dos.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
    'port_c_scope_12813: {
        i = 0 as ::core::ffi::c_int;
        while i < i_cell_a[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_12825: {
                'port_c_scope_12826: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i_cell_a[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_12842: {
                            free(*(*cell_a.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*cell_a.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(cell_a as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Spectra_NEGF(
    mut pdos_n: ::core::ffi::c_int,
    mut pdos_atoms: *mut ::core::ffi::c_int,
    mut basename: *mut ::core::ffi::c_char,
    mut extension: *mut ::core::ffi::c_char,
    mut Dos_N: ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut EIGEN: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ev: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut neg: ::core::ffi::c_int,
    mut Dos_emin: ::core::ffi::c_double,
    mut Dos_emax: ::core::ffi::c_double,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut MaxL: ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut Spe_Num_Relation: *mut *mut ::core::ffi::c_int,
) {
    let mut Max_tnoA: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut eg: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut rval: ::core::ffi::c_double = 0.;
    let mut xa: ::core::ffi::c_double = 0.;
    let mut DosE: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Dos: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    let mut pi2: ::core::ffi::c_double = 0.;
    let mut factor: ::core::ffi::c_double = 0.;
    let mut iewidth: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut iecenter: ::core::ffi::c_int = 0;
    let mut iatom: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut M: ::core::ffi::c_int = 0;
    let mut LM: ::core::ffi::c_int = 0;
    static mut Lname: [*mut ::core::ffi::c_char; 5] = [
        b"s\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"p\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"d\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"f\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"g\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut dossum: [::core::ffi::c_double; 2] = [0.; 2];
    let mut MulP: [::core::ffi::c_double; 5] = [0.; 5];
    let mut dE: ::core::ffi::c_double = 0.;
    let mut file_Dos: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_Dos: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut q: ::core::ffi::c_int = 0;
    let mut sw: ::core::ffi::c_int = 0;
    let mut h: ::core::ffi::c_double = 0.;
    let mut s1: ::core::ffi::c_double = 0.;
    let mut s2: ::core::ffi::c_double = 0.;
    let vla = 2 as ::core::ffi::c_int as usize;
    let vla_0 = Dos_N as usize;
    let mut ssum: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    let vla_1 = 2 as ::core::ffi::c_int as usize;
    let vla_2 = Dos_N as usize;
    let mut Doss: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla_1 * vla_2);
    printf(
        b"<Spectra_%s> start\n\0" as *const u8 as *const ::core::ffi::c_char,
        extension,
    );
    Max_tnoA = 0 as ::core::ffi::c_int;
    'port_c_scope_15730: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum {
            'port_c_scope_17717: {
                wanA = *WhatSpecies.offset(i as isize);
                if Max_tnoA < *Spe_Total_CNO.offset(wanA as isize) {
                    Max_tnoA = *Spe_Total_CNO.offset(wanA as isize);
                }
            }
            i += 1;
        }
    }
    DosE = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    N_Dos = 4 as ::core::ffi::c_int;
    i_Dos[0 as ::core::ffi::c_int as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
    i_Dos[1 as ::core::ffi::c_int as usize] = atomnum;
    i_Dos[2 as ::core::ffi::c_int as usize] = Max_tnoA;
    i_Dos[3 as ::core::ffi::c_int as usize] = Dos_N;
    Dos = malloc_multidimarray(
        b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        N_Dos,
        &raw mut i_Dos as *mut ::core::ffi::c_int,
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_15738: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            'port_c_scope_17621: {
                *DosE.offset(ie as isize) = *(*(*(*(*EIGEN
                    .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(0 as ::core::ffi::c_int as isize))
                .offset(ie as isize);
            }
            ie += 1;
        }
    }
    'port_c_scope_15739: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_17497: {
                'port_c_scope_17498: {
                    ieg = 0 as ::core::ffi::c_int;
                    while ieg < neg {
                        'port_c_scope_17502: {
                            'port_c_scope_17503: {
                                GA_AN = 0 as ::core::ffi::c_int;
                                while GA_AN < atomnum {
                                    'port_c_scope_17507: {
                                        wanA = *WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                        'port_c_scope_17510: {
                                            i1 = 0 as ::core::ffi::c_int;
                                            while i1 < tnoA {
                                                'port_c_scope_17514: {
                                                    rval = *(*(*(*(*(*(*ev
                                                        .offset(spin as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(ieg as isize);
                                                    *(*(*(*Dos.offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                    .offset(i1 as isize))
                                                    .offset(ieg as isize) = rval / eV2Hartree;
                                                }
                                                i1 += 1;
                                            }
                                        }
                                    }
                                    GA_AN += 1;
                                }
                            }
                        }
                        ieg += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    'port_c_scope_15740: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_16618: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                'port_c_scope_16622: {
                    L = 0 as ::core::ffi::c_int;
                    while L <= MaxL {
                        'port_c_scope_16626: {
                            if *(*Spe_Num_CBasis.offset(wanA as isize)).offset(L as isize)
                                > 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_16629: {
                                    'port_c_scope_16630: {
                                        M = 0 as ::core::ffi::c_int;
                                        while M < 2 as ::core::ffi::c_int * L
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_16634: {
                                                LM = 100 as ::core::ffi::c_int * L
                                                    + M
                                                    + 1 as ::core::ffi::c_int;
                                                sprintf(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"%s.PDOS.%s.atom%d.%s%d\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    basename,
                                                    extension,
                                                    *pdos_atoms.offset(iatom as isize),
                                                    Lname[L as usize],
                                                    M + 1 as ::core::ffi::c_int,
                                                );
                                                fp_Dos = fopen(
                                                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                                                    b"w\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if fp_Dos == NULL.cast() {
                                                    'port_c_scope_16648: {
                                                        #[cfg(xt3)]
                                                        crate::OpticalConductivityMain::setvbuf(
                                                            fp_Dos.cast(),
                                                            fp_buf.as_mut_ptr(),
                                                            crate::OpticalConductivityMain::_IOFBF,
                                                            fp_bsize as size_t,
                                                        );
                                                        printf(
                                                            b"cannot open %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                } else {
                                                    'port_c_scope_16649: {
                                                        printf(
                                                            b"make %s\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut file_Dos
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                        h = (*DosE.offset(
                                                            (Dos_N - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        ) - *DosE.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        )) / (Dos_N - 1 as ::core::ffi::c_int)
                                                            as ::core::ffi::c_double
                                                            * eV2Hartree;
                                                        sw = 2 as ::core::ffi::c_int;
                                                        'port_c_scope_16653: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_17278: {
                                                                    'port_c_scope_17279: {
                                                                        ie =
                                                                            1 as ::core::ffi::c_int;
                                                                        while ie < Dos_N {
                                                                            'port_c_scope_17283: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize) = 0.0f64;
                                                                            }
                                                                            ie += 1;
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_16654: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_16846: {
                                                                    if sw == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_16849: {
                                                                            'port_c_scope_17111: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_17115: {
                                                                                        s1 = 0.0f64;
                                                                                        'port_c_scope_17117: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_17162: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_17164: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_17181: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_17184: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 1;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (0.5f64
                                                                                            * (*Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(0 as ::core::ffi::c_int as isize)
                                                                                                + *Doss
                                                                                                    .as_mut_ptr()
                                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                                    .offset(q as isize)) + s1) * h;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_16850: {
                                                                            'port_c_scope_16851: {
                                                                                q = 0 as ::core::ffi::c_int;
                                                                                while q < Dos_N {
                                                                                    'port_c_scope_16855: {
                                                                                        s1 = 0.0f64;
                                                                                        s2 = 0.0f64;
                                                                                        'port_c_scope_16858: {
                                                                                            ie = 1 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_17005: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_17007: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_17024: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_17027: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s1
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        'port_c_scope_16859: {
                                                                                            ie = 2 as ::core::ffi::c_int;
                                                                                            while ie
                                                                                                < q
                                                                                            {
                                                                                                'port_c_scope_16910: {
                                                                                                    *Doss
                                                                                                        .as_mut_ptr()
                                                                                                        .offset(spin as isize * vla_2 as isize)
                                                                                                        .offset(ie as isize) = 0.0f64;
                                                                                                    'port_c_scope_16912: {
                                                                                                        i1 = 0 as ::core::ffi::c_int;
                                                                                                        while i1 < tnoA {
                                                                                                            'port_c_scope_16929: {
                                                                                                                if LM
                                                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                                                        .offset(i1 as isize)
                                                                                                                {
                                                                                                                    'port_c_scope_16932: {
                                                                                                                        *Doss
                                                                                                                            .as_mut_ptr()
                                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                                            .offset(ie as isize)
                                                                                                                            += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                                                .offset(i1 as isize))
                                                                                                                                .offset(ie as isize);
                                                                                                                    }
                                                                                                                }
                                                                                                            }
                                                                                                            i1 += 1;
                                                                                                        }
                                                                                                    }
                                                                                                    s2
                                                                                                        += *Doss
                                                                                                            .as_mut_ptr()
                                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                ie += 2 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                        *ssum
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_0 as isize)
                                                                                            .offset(q as isize) = (*Doss
                                                                                            .as_mut_ptr()
                                                                                            .offset(spin as isize * vla_2 as isize)
                                                                                            .offset(0 as ::core::ffi::c_int as isize) + 4.0f64 * s1
                                                                                            + 2.0f64 * s2
                                                                                            + *Doss
                                                                                                .as_mut_ptr()
                                                                                                .offset(spin as isize * vla_2 as isize)
                                                                                                .offset(q as isize)) * h / 3.0f64;
                                                                                    }
                                                                                    q += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
                                                            }
                                                        }
                                                        'port_c_scope_16655: {
                                                            ie = 0 as ::core::ffi::c_int;
                                                            while ie < Dos_N {
                                                                'port_c_scope_16659: {
                                                                    'port_c_scope_16660: {
                                                                        spin =
                                                                            0 as ::core::ffi::c_int;
                                                                        while spin <= SpinP_switch {
                                                                            dossum[spin as usize] =
                                                                                0.0f64;
                                                                            spin += 1;
                                                                        }
                                                                    }
                                                                    'port_c_scope_16661: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_16753: {
                                                                                if LM
                                                                                    == *(*Spe_Num_Relation.offset(wanA as isize))
                                                                                        .offset(i1 as isize)
                                                                                {
                                                                                    'port_c_scope_16756: {
                                                                                        'port_c_scope_16757: {
                                                                                            spin = 0 as ::core::ffi::c_int;
                                                                                            while spin <= SpinP_switch {
                                                                                                'port_c_scope_16761: {
                                                                                                    dossum[spin as usize]
                                                                                                        += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                                            .offset(i1 as isize))
                                                                                                            .offset(ie as isize);
                                                                                                }
                                                                                                spin += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    if SpinP_switch
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_16664: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize],
                                                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(1 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize),
                                                                            );
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_16665: {
                                                                            fprintf(
                                                                                fp_Dos,
                                                                                b"%lf %lf %lf\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                                                *ssum
                                                                                    .as_mut_ptr()
                                                                                    .offset(0 as ::core::ffi::c_int as isize * vla_0 as isize)
                                                                                    .offset(ie as isize) * 2.0f64,
                                                                            );
                                                                        }
                                                                    }
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                                if !fp_Dos.is_null() {
                                                    fclose(fp_Dos);
                                                }
                                            }
                                            M += 1;
                                        }
                                    }
                                }
                            }
                        }
                        L += 1;
                    }
                }
            }
            iatom += 1;
        }
    }
    'port_c_scope_15741: {
        iatom = 0 as ::core::ffi::c_int;
        while iatom < pdos_n {
            'port_c_scope_15858: {
                GA_AN = *pdos_atoms.offset(iatom as isize) - 1 as ::core::ffi::c_int;
                wanA = *WhatSpecies.offset(GA_AN as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                sprintf(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"%s.PDOS.%s.atom%d\0" as *const u8 as *const ::core::ffi::c_char,
                    basename,
                    extension,
                    *pdos_atoms.offset(iatom as isize),
                );
                fp_Dos = fopen(
                    &raw mut file_Dos as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if fp_Dos == NULL.cast() {
                    'port_c_scope_15875: {
                        #[cfg(xt3)]
                        crate::OpticalConductivityMain::setvbuf(
                            fp_Dos.cast(),
                            fp_buf.as_mut_ptr(),
                            crate::OpticalConductivityMain::_IOFBF,
                            fp_bsize as size_t,
                        );
                        printf(
                            b"cannot open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    'port_c_scope_15876: {
                        printf(
                            b"make %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file_Dos as *mut ::core::ffi::c_char,
                        );
                        h = (*DosE.offset((Dos_N - 1 as ::core::ffi::c_int) as isize)
                            - *DosE.offset(0 as ::core::ffi::c_int as isize))
                            / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                            * eV2Hartree;
                        sw = 2 as ::core::ffi::c_int;
                        'port_c_scope_15880: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_16468: {
                                    'port_c_scope_16469: {
                                        ie = 1 as ::core::ffi::c_int;
                                        while ie < Dos_N {
                                            'port_c_scope_16473: {
                                                *Doss
                                                    .as_mut_ptr()
                                                    .offset(spin as isize * vla_2 as isize)
                                                    .offset(ie as isize) = 0.0f64;
                                            }
                                            ie += 1;
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_15881: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= SpinP_switch {
                                'port_c_scope_16069: {
                                    if sw == 1 as ::core::ffi::c_int {
                                        'port_c_scope_16072: {
                                            'port_c_scope_16315: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_16319: {
                                                        s1 = 0.0f64;
                                                        'port_c_scope_16321: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_16366: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_16368: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_16385: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 1;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (0.5f64
                                                            * (*Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                )
                                                                + *Doss
                                                                    .as_mut_ptr()
                                                                    .offset(
                                                                        spin as isize
                                                                            * vla_2 as isize,
                                                                    )
                                                                    .offset(q as isize))
                                                            + s1)
                                                            * h;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_16073: {
                                            'port_c_scope_16074: {
                                                q = 0 as ::core::ffi::c_int;
                                                while q < Dos_N {
                                                    'port_c_scope_16078: {
                                                        s1 = 0.0f64;
                                                        s2 = 0.0f64;
                                                        'port_c_scope_16081: {
                                                            ie = 1 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_16224: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_16226: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_16243: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s1 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        'port_c_scope_16082: {
                                                            ie = 2 as ::core::ffi::c_int;
                                                            while ie < q {
                                                                'port_c_scope_16144: {
                                                                    *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize) =
                                                                        0.0f64;
                                                                    'port_c_scope_16146: {
                                                                        i1 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while i1 < tnoA {
                                                                            'port_c_scope_16163: {
                                                                                *Doss
                                                                                    .as_mut_ptr()
                                                                                    .offset(spin as isize * vla_2 as isize)
                                                                                    .offset(ie as isize)
                                                                                    += *(*(*(*Dos.offset(spin as isize)).offset(GA_AN as isize))
                                                                                        .offset(i1 as isize))
                                                                                        .offset(ie as isize);
                                                                            }
                                                                            i1 += 1;
                                                                        }
                                                                    }
                                                                    s2 += *Doss
                                                                        .as_mut_ptr()
                                                                        .offset(
                                                                            spin as isize
                                                                                * vla_2 as isize,
                                                                        )
                                                                        .offset(ie as isize);
                                                                }
                                                                ie += 2 as ::core::ffi::c_int;
                                                            }
                                                        }
                                                        *ssum
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_0 as isize)
                                                            .offset(q as isize) = (*Doss
                                                            .as_mut_ptr()
                                                            .offset(spin as isize * vla_2 as isize)
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            )
                                                            + 4.0f64 * s1
                                                            + 2.0f64 * s2
                                                            + *Doss
                                                                .as_mut_ptr()
                                                                .offset(
                                                                    spin as isize * vla_2 as isize,
                                                                )
                                                                .offset(q as isize))
                                                            * h
                                                            / 3.0f64;
                                                    }
                                                    q += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                spin += 1;
                            }
                        }
                        'port_c_scope_15882: {
                            ie = 0 as ::core::ffi::c_int;
                            while ie < Dos_N {
                                'port_c_scope_15886: {
                                    'port_c_scope_15887: {
                                        spin = 0 as ::core::ffi::c_int;
                                        while spin <= SpinP_switch {
                                            dossum[spin as usize] = 0.0f64;
                                            spin += 1;
                                        }
                                    }
                                    'port_c_scope_15888: {
                                        i1 = 0 as ::core::ffi::c_int;
                                        while i1 < tnoA {
                                            'port_c_scope_15989: {
                                                'port_c_scope_15990: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= SpinP_switch {
                                                        dossum[spin as usize] += *(*(*(*Dos
                                                            .offset(spin as isize))
                                                        .offset(GA_AN as isize))
                                                        .offset(i1 as isize))
                                                        .offset(ie as isize);
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            i1 += 1;
                                        }
                                    }
                                    if SpinP_switch == 1 as ::core::ffi::c_int {
                                        'port_c_scope_15891: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize],
                                                -dossum[1 as ::core::ffi::c_int as usize],
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        1 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize),
                                            );
                                        }
                                    } else {
                                        'port_c_scope_15892: {
                                            fprintf(
                                                fp_Dos,
                                                b"%lf %lf %lf\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *DosE.offset(ie as isize) * eV2Hartree,
                                                dossum[0 as ::core::ffi::c_int as usize] * 2.0f64,
                                                *ssum
                                                    .as_mut_ptr()
                                                    .offset(
                                                        0 as ::core::ffi::c_int as isize
                                                            * vla_0 as isize,
                                                    )
                                                    .offset(ie as isize)
                                                    * 2.0f64,
                                            );
                                        }
                                    }
                                }
                                ie += 1;
                            }
                        }
                    }
                }
                if !fp_Dos.is_null() {
                    fclose(fp_Dos);
                }
            }
            iatom += 1;
        }
    }
    free(DosE as *mut ::core::ffi::c_void);
    'port_c_scope_15743: {
        i = 0 as ::core::ffi::c_int;
        while i < i_Dos[0 as ::core::ffi::c_int as usize] {
            'port_c_scope_15755: {
                'port_c_scope_15756: {
                    j = 0 as ::core::ffi::c_int;
                    while j < i_Dos[1 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15772: {
                            'port_c_scope_15773: {
                                k = 0 as ::core::ffi::c_int;
                                while k < i_Dos[2 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_15793: {
                                        free(
                                            *(*(*Dos.offset(i as isize)).offset(j as isize))
                                                .offset(k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            free(*(*Dos.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*Dos.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dos as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn Spe_Num_CBasis2Relation(
    mut SpeciesNum: ::core::ffi::c_int,
    mut MaxL: ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int,
    mut Spe_Num_Relation: *mut *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    'port_c_scope_17785: {
        i = 0 as ::core::ffi::c_int;
        while i < SpeciesNum {
            'port_c_scope_17789: {
                id = 0 as ::core::ffi::c_int;
                'port_c_scope_17791: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= MaxL {
                        'port_c_scope_17837: {
                            if *(*Spe_Num_CBasis.offset(i as isize)).offset(j as isize)
                                > 0 as ::core::ffi::c_int
                            {
                                'port_c_scope_17840: {
                                    'port_c_scope_17841: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < *(*Spe_Num_CBasis.offset(i as isize))
                                            .offset(j as isize)
                                        {
                                            'port_c_scope_17845: {
                                                'port_c_scope_17846: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < 2 as ::core::ffi::c_int * j
                                                        + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_17850: {
                                                            let fresh3 = id;
                                                            id = id + 1;
                                                            *(*Spe_Num_Relation
                                                                .offset(i as isize))
                                                            .offset(fresh3 as isize) =
                                                                100 as ::core::ffi::c_int * j
                                                                    + l
                                                                    + 1 as ::core::ffi::c_int;
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                            }
                        }
                        j += 1;
                    }
                }
                'port_c_scope_17792: {
                    j = 0 as ::core::ffi::c_int;
                    while j < *Spe_Total_CNO.offset(i as isize) {
                        'port_c_scope_17802: {
                            printf(
                                b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                                *(*Spe_Num_Relation.offset(i as isize)).offset(j as isize),
                            );
                        }
                        j += 1;
                    }
                }
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn input_file_eg(
    mut file_eg: *mut ::core::ffi::c_char,
    mut mode: *mut ::core::ffi::c_int,
    mut NonCol: *mut ::core::ffi::c_int,
    mut n: *mut ::core::ffi::c_int,
    mut emin: *mut ::core::ffi::c_double,
    mut emax: *mut ::core::ffi::c_double,
    mut iemin: *mut ::core::ffi::c_int,
    mut iemax: *mut ::core::ffi::c_int,
    mut SpinP_switch: *mut ::core::ffi::c_int,
    mut Kgrid: *mut ::core::ffi::c_int,
    mut atomnum: *mut ::core::ffi::c_int,
    mut WhatSpecies: *mut *mut ::core::ffi::c_int,
    mut SpeciesNum: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut *mut ::core::ffi::c_int,
    mut Max_tnoA: *mut ::core::ffi::c_int,
    mut MaxL: *mut ::core::ffi::c_int,
    mut Spe_Num_CBasis: *mut *mut *mut ::core::ffi::c_int,
    mut Spe_Num_Relation: *mut *mut *mut ::core::ffi::c_int,
    mut ChemP: *mut ::core::ffi::c_double,
    mut Angle0_Spin: *mut *mut ::core::ffi::c_double,
    mut Angle1_Spin: *mut *mut ::core::ffi::c_double,
    mut ko: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
) {
    let mut r_vec: [::core::ffi::c_double; 10] = [0.; 10];
    let mut r_vec2: [::core::ffi::c_double; 10] = [0.; 10];
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut i_vec2: [::core::ffi::c_int; 10] = [0; 10];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut N_Spe_Num_CBasis: ::core::ffi::c_int = 0;
    let mut i_Spe_Num_CBasis: [::core::ffi::c_int; 10] = [0; 10];
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut N_Spe_Num_Relation: ::core::ffi::c_int = 0;
    let mut i_Spe_Num_Relation: [::core::ffi::c_int; 10] = [0; 10];
    let mut N_ko: ::core::ffi::c_int = 0;
    let mut i_ko: [::core::ffi::c_int; 10] = [0; 10];
    let mut i: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    input_open(file_eg);
    input_int(
        b"mode\0" as *const u8 as *const ::core::ffi::c_char,
        mode,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"NonCol\0" as *const u8 as *const ::core::ffi::c_char,
        NonCol,
        0 as ::core::ffi::c_int,
    );
    if *mode == 5 as ::core::ffi::c_int {
        'port_c_scope_17978: {
            input_int(
                b"Nspin\0" as *const u8 as *const ::core::ffi::c_char,
                SpinP_switch,
                0 as ::core::ffi::c_int,
            );
            r_vec2[0 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec2[1 as ::core::ffi::c_int as usize] = 0.0f64;
            input_doublev(
                b"Erange\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut r_vec as *mut ::core::ffi::c_double,
                &raw mut r_vec2 as *mut ::core::ffi::c_double,
            );
            *emin = r_vec[0 as ::core::ffi::c_int as usize];
            *emax = r_vec[1 as ::core::ffi::c_int as usize];
            input_int(
                b"atomnum\0" as *const u8 as *const ::core::ffi::c_char,
                atomnum,
                0 as ::core::ffi::c_int,
            );
            *WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(*atomnum as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<WhatSpecies\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast() {
                'port_c_scope_19653: {
                    'port_c_scope_19666: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *atomnum {
                            'port_c_scope_19689: {
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*WhatSpecies).offset(i as isize) as *mut ::core::ffi::c_int,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"WhatSpecies>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_19669: {
                            printf(
                                b"format error near WhatSpecies>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_19654: {
                    printf(
                        b"<WhatSpecies is not found\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
            input_int(
                b"SpeciesNum\0" as *const u8 as *const ::core::ffi::c_char,
                SpeciesNum,
                0 as ::core::ffi::c_int,
            );
            *Spe_Total_CNO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(*SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<Spe_Total_CNO\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast() {
                'port_c_scope_19552: {
                    'port_c_scope_19565: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *SpeciesNum {
                            'port_c_scope_19588: {
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*Spe_Total_CNO).offset(i as isize) as *mut ::core::ffi::c_int,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Spe_Total_CNO>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_19568: {
                            printf(
                                b"format error near Spe_Total_CNO>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_19553: {
                    printf(
                        b"<Spe_Total_CNO is not found\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
            *Max_tnoA = *(*Spe_Total_CNO).offset(0 as ::core::ffi::c_int as isize);
            'port_c_scope_19135: {
                i = 1 as ::core::ffi::c_int;
                while i < *SpeciesNum {
                    'port_c_scope_19499: {
                        if *Max_tnoA < *(*Spe_Total_CNO).offset(i as isize) {
                            *Max_tnoA = *(*Spe_Total_CNO).offset(i as isize);
                        }
                    }
                    i += 1;
                }
            }
            printf(
                b"Max of Spe_Total_CNO = %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Max_tnoA,
            );
            input_int(
                b"MaxL\0" as *const u8 as *const ::core::ffi::c_char,
                MaxL,
                4 as ::core::ffi::c_int,
            );
            N_Spe_Num_CBasis = 2 as ::core::ffi::c_int;
            i_Spe_Num_CBasis[0 as ::core::ffi::c_int as usize] = *SpeciesNum;
            i_Spe_Num_CBasis[1 as ::core::ffi::c_int as usize] = *MaxL + 1 as ::core::ffi::c_int;
            *Spe_Num_CBasis = malloc_multidimarray(
                b"int\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                N_Spe_Num_CBasis,
                &raw mut i_Spe_Num_CBasis as *mut ::core::ffi::c_int,
            ) as *mut *mut ::core::ffi::c_int;
            fp = input_find(b"<Spe_Num_CBasis\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast() {
                'port_c_scope_19346: {
                    'port_c_scope_19359: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *SpeciesNum {
                            'port_c_scope_19382: {
                                'port_c_scope_19383: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= *MaxL {
                                        'port_c_scope_19387: {
                                            fscanf(
                                                fp,
                                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                (*(*Spe_Num_CBasis).offset(i as isize))
                                                    .offset(j as isize)
                                                    as *mut ::core::ffi::c_int,
                                            );
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Spe_Num_CBasis>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_19362: {
                            printf(
                                b"format error near Spe_Num_CBasis>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_19347: {
                    printf(
                        b"<Spe_Num_CBasis is not found\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
            N_Spe_Num_Relation = 2 as ::core::ffi::c_int;
            i_Spe_Num_Relation[0 as ::core::ffi::c_int as usize] = *SpeciesNum;
            i_Spe_Num_Relation[1 as ::core::ffi::c_int as usize] = *Max_tnoA;
            *Spe_Num_Relation = malloc_multidimarray(
                b"int\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                N_Spe_Num_Relation,
                &raw mut i_Spe_Num_Relation as *mut ::core::ffi::c_int,
            ) as *mut *mut ::core::ffi::c_int;
            Spe_Num_CBasis2Relation(
                *SpeciesNum,
                *MaxL,
                *Spe_Total_CNO,
                *Spe_Num_CBasis,
                *Spe_Num_Relation,
            );
            input_double(
                b"ChemP\0" as *const u8 as *const ::core::ffi::c_char,
                ChemP,
                0.0f64,
            );
            if *NonCol == 1 as ::core::ffi::c_int {
                'port_c_scope_19151: {
                    *Angle0_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(*atomnum as size_t),
                    ) as *mut ::core::ffi::c_double;
                    *Angle1_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(*atomnum as size_t),
                    ) as *mut ::core::ffi::c_double;
                    fp = input_find(b"<SpinAngle\0" as *const u8 as *const ::core::ffi::c_char);
                    if fp != NULL.cast() {
                        'port_c_scope_19156: {
                            'port_c_scope_19169: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *atomnum {
                                    'port_c_scope_19192: {
                                        fscanf(
                                            fp,
                                            b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                            (*Angle0_Spin).offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            (*Angle0_Spin).offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            if input_last(
                                b"SpinAngle>\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                'port_c_scope_19172: {
                                    printf(
                                        b"format error near SpinAngle>\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    exit(10 as ::core::ffi::c_int);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_19157: {
                            printf(
                                b"<SpinAngle is not found\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            }
        }
    } else {
        'port_c_scope_17979: {
            input_int(
                b"N\0" as *const u8 as *const ::core::ffi::c_char,
                n,
                0 as ::core::ffi::c_int,
            );
            r_vec2[0 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec2[1 as ::core::ffi::c_int as usize] = 0.0f64;
            input_doublev(
                b"Erange\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut r_vec as *mut ::core::ffi::c_double,
                &raw mut r_vec2 as *mut ::core::ffi::c_double,
            );
            *emin = r_vec[0 as ::core::ffi::c_int as usize];
            *emax = r_vec[1 as ::core::ffi::c_int as usize];
            i_vec2[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec2[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec2[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            input_intv(
                b"irange\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut i_vec as *mut ::core::ffi::c_int,
                &raw mut i_vec2 as *mut ::core::ffi::c_int,
            );
            *iemin = i_vec[0 as ::core::ffi::c_int as usize];
            *iemax = i_vec[1 as ::core::ffi::c_int as usize];
            input_int(
                b"Nspin\0" as *const u8 as *const ::core::ffi::c_char,
                SpinP_switch,
                0 as ::core::ffi::c_int,
            );
            i_vec2[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec2[1 as ::core::ffi::c_int as usize] = i_vec2[2 as ::core::ffi::c_int as usize];
            i_vec2[0 as ::core::ffi::c_int as usize] = i_vec2[1 as ::core::ffi::c_int as usize];
            input_intv(
                b"Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
                Kgrid as *mut ::core::ffi::c_int,
                &raw mut i_vec2 as *mut ::core::ffi::c_int,
            );
            input_int(
                b"atomnum\0" as *const u8 as *const ::core::ffi::c_char,
                atomnum,
                0 as ::core::ffi::c_int,
            );
            *WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(*atomnum as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<WhatSpecies\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast() {
                'port_c_scope_18887: {
                    'port_c_scope_18900: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *atomnum {
                            'port_c_scope_18923: {
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*WhatSpecies).offset(i as isize) as *mut ::core::ffi::c_int,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"WhatSpecies>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_18903: {
                            printf(
                                b"format error near WhatSpecies>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_18888: {
                    printf(
                        b"<WhatSpecies is not found\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
            input_int(
                b"SpeciesNum\0" as *const u8 as *const ::core::ffi::c_char,
                SpeciesNum,
                0 as ::core::ffi::c_int,
            );
            *Spe_Total_CNO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(*SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<Spe_Total_CNO\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast() {
                'port_c_scope_18784: {
                    'port_c_scope_18797: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *SpeciesNum {
                            'port_c_scope_18822: {
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*Spe_Total_CNO).offset(i as isize) as *mut ::core::ffi::c_int,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Spe_Total_CNO>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_18800: {
                            printf(
                                b"format error near Spe_Total_CNO>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_18785: {
                    printf(
                        b"<Spe_Total_CNO is not found\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
            *Max_tnoA = *(*Spe_Total_CNO).offset(0 as ::core::ffi::c_int as isize);
            'port_c_scope_18002: {
                i = 1 as ::core::ffi::c_int;
                while i < *SpeciesNum {
                    'port_c_scope_18731: {
                        if *Max_tnoA < *(*Spe_Total_CNO).offset(i as isize) {
                            *Max_tnoA = *(*Spe_Total_CNO).offset(i as isize);
                        }
                    }
                    i += 1;
                }
            }
            printf(
                b"Max of Spe_Total_CNO = %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                *Max_tnoA,
            );
            input_int(
                b"MaxL\0" as *const u8 as *const ::core::ffi::c_char,
                MaxL,
                4 as ::core::ffi::c_int,
            );
            N_Spe_Num_CBasis = 2 as ::core::ffi::c_int;
            i_Spe_Num_CBasis[0 as ::core::ffi::c_int as usize] = *SpeciesNum;
            i_Spe_Num_CBasis[1 as ::core::ffi::c_int as usize] = *MaxL + 1 as ::core::ffi::c_int;
            *Spe_Num_CBasis = malloc_multidimarray(
                b"int\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                N_Spe_Num_CBasis,
                &raw mut i_Spe_Num_CBasis as *mut ::core::ffi::c_int,
            ) as *mut *mut ::core::ffi::c_int;
            fp = input_find(b"<Spe_Num_CBasis\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast() {
                'port_c_scope_18572: {
                    'port_c_scope_18585: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *SpeciesNum {
                            'port_c_scope_18609: {
                                'port_c_scope_18610: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= *MaxL {
                                        'port_c_scope_18614: {
                                            fscanf(
                                                fp,
                                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                (*(*Spe_Num_CBasis).offset(i as isize))
                                                    .offset(j as isize)
                                                    as *mut ::core::ffi::c_int,
                                            );
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Spe_Num_CBasis>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_18588: {
                            printf(
                                b"format error near Spe_Num_CBasis>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_18573: {
                    printf(
                        b"<Spe_Num_CBasis is not found\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
            N_Spe_Num_Relation = 2 as ::core::ffi::c_int;
            i_Spe_Num_Relation[0 as ::core::ffi::c_int as usize] = *SpeciesNum;
            i_Spe_Num_Relation[1 as ::core::ffi::c_int as usize] = *Max_tnoA;
            *Spe_Num_Relation = malloc_multidimarray(
                b"int\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                N_Spe_Num_Relation,
                &raw mut i_Spe_Num_Relation as *mut ::core::ffi::c_int,
            ) as *mut *mut ::core::ffi::c_int;
            Spe_Num_CBasis2Relation(
                *SpeciesNum,
                *MaxL,
                *Spe_Total_CNO,
                *Spe_Num_CBasis,
                *Spe_Num_Relation,
            );
            input_double(
                b"ChemP\0" as *const u8 as *const ::core::ffi::c_char,
                ChemP,
                0.0f64,
            );
            if *NonCol == 1 as ::core::ffi::c_int {
                'port_c_scope_18370: {
                    *Angle0_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(*atomnum as size_t),
                    ) as *mut ::core::ffi::c_double;
                    *Angle1_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(*atomnum as size_t),
                    ) as *mut ::core::ffi::c_double;
                    fp = input_find(b"<SpinAngle\0" as *const u8 as *const ::core::ffi::c_char);
                    if fp != NULL.cast() {
                        'port_c_scope_18375: {
                            'port_c_scope_18388: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *atomnum {
                                    'port_c_scope_18413: {
                                        fscanf(
                                            fp,
                                            b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                            (*Angle0_Spin).offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            (*Angle0_Spin).offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            if input_last(
                                b"SpinAngle>\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                'port_c_scope_18391: {
                                    printf(
                                        b"format error near SpinAngle>\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    exit(10 as ::core::ffi::c_int);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_18376: {
                            printf(
                                b"<SpinAngle is not found\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            fp = input_find(b"<Eigenvalues\0" as *const u8 as *const ::core::ffi::c_char);
            if fp != NULL.cast() {
                'port_c_scope_18019: {
                    N_ko = 5 as ::core::ffi::c_int;
                    i = 0 as ::core::ffi::c_int;
                    let fresh4 = i;
                    i = i + 1;
                    i_ko[fresh4 as usize] = *SpinP_switch + 1 as ::core::ffi::c_int;
                    let fresh5 = i;
                    i = i + 1;
                    i_ko[fresh5 as usize] = *Kgrid.offset(0 as ::core::ffi::c_int as isize);
                    let fresh6 = i;
                    i = i + 1;
                    i_ko[fresh6 as usize] = *Kgrid.offset(1 as ::core::ffi::c_int as isize);
                    let fresh7 = i;
                    i = i + 1;
                    i_ko[fresh7 as usize] = *Kgrid.offset(2 as ::core::ffi::c_int as isize);
                    let fresh8 = i;
                    i = i + 1;
                    i_ko[fresh8 as usize] = *iemax - *iemin + 1 as ::core::ffi::c_int;
                    *ko = malloc_multidimarray(
                        b"double\0" as *const u8 as *const ::core::ffi::c_char
                            as *mut ::core::ffi::c_char,
                        N_ko,
                        &raw mut i_ko as *mut ::core::ffi::c_int,
                    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_18041: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *Kgrid.offset(0 as ::core::ffi::c_int as isize) {
                            'port_c_scope_18066: {
                                'port_c_scope_18067: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < *Kgrid.offset(1 as ::core::ffi::c_int as isize) {
                                        'port_c_scope_18071: {
                                            'port_c_scope_18072: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *Kgrid
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                {
                                                    'port_c_scope_18076: {
                                                        'port_c_scope_18077: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= *SpinP_switch {
                                                                'port_c_scope_18081: {
                                                                    fscanf(
                                                                        fp,
                                                                        b"%d%d%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                        &raw mut i1,
                                                                        &raw mut j1,
                                                                        &raw mut k1,
                                                                    );
                                                                    'port_c_scope_18083: {
                                                                        ie = *iemin;
                                                                        while ie <= *iemax {
                                                                            'port_c_scope_18087: {
                                                                                fscanf(
                                                                                    fp,
                                                                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                    (*(*(*(*(*ko).offset(spin as isize)).offset(i1 as isize))
                                                                                        .offset(j1 as isize))
                                                                                        .offset(k1 as isize))
                                                                                        .offset((ie - *iemin) as isize)
                                                                                        as *mut ::core::ffi::c_double,
                                                                                );
                                                                                *(*(*(*(*(*ko).offset(spin as isize)).offset(i1 as isize))
                                                                                    .offset(j1 as isize))
                                                                                    .offset(k1 as isize))
                                                                                    .offset((ie - *iemin) as isize) = *(*(*(*(*(*ko)
                                                                                    .offset(spin as isize))
                                                                                    .offset(i1 as isize))
                                                                                    .offset(j1 as isize))
                                                                                    .offset(k1 as isize))
                                                                                    .offset((ie - *iemin) as isize) - *ChemP;
                                                                            }
                                                                            ie += 1;
                                                                        }
                                                                    }
                                                                }
                                                                spin += 1;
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
                    if input_last(b"Eigenvalues>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_18044: {
                            printf(
                                b"format error near Eigenvalues>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(10 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_18020: {
                    printf(
                        b"cannot find <Eigenvalues\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
        }
    }
    input_close();
}
#[no_mangle]
pub unsafe extern "C" fn input_file_ev(
    mut file_ev: *mut ::core::ffi::c_char,
    mut mode: ::core::ffi::c_int,
    mut NonCol: ::core::ffi::c_int,
    mut Max_tnoA: ::core::ffi::c_int,
    mut Kgrid: *mut ::core::ffi::c_int,
    mut SpinP_switch: ::core::ffi::c_int,
    mut iemin: ::core::ffi::c_int,
    mut iemax: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut ev: *mut *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut ChemP: ::core::ffi::c_double,
) {
    let mut N_ev: ::core::ffi::c_int = 0;
    let mut i_ev: [::core::ffi::c_int; 10] = [0; 10];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut i1: ::core::ffi::c_int = 0;
    let mut j1: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 10] = [0; 10];
    let mut fSD: *mut ::core::ffi::c_float = ::core::ptr::null_mut::<::core::ffi::c_float>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut keyword: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    if mode == 5 as ::core::ffi::c_int {
        'port_c_scope_19858: {
            input_open(file_ev);
            CGlobals::Msize1 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            CGlobals::EigenE = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            CGlobals::PDOS = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            if NonCol == 0 as ::core::ffi::c_int {
                'port_c_scope_20623: {
                    'port_c_scope_21191: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin <= SpinP_switch {
                            'port_c_scope_21195: {
                                let fresh9 = &raw mut *CGlobals::Msize1.offset(spin as isize);
                                *fresh9 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                        .wrapping_mul(atomnum as size_t),
                                )
                                    as *mut ::core::ffi::c_int;
                                let fresh10 = &raw mut *CGlobals::EigenE.offset(spin as isize);
                                *fresh10 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(atomnum as size_t),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                let fresh11 = &raw mut *CGlobals::PDOS.offset(spin as isize);
                                *fresh11 = malloc(
                                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(atomnum as size_t),
                                )
                                    as *mut *mut *mut ::core::ffi::c_double;
                                'port_c_scope_21199: {
                                    GA_AN = 0 as ::core::ffi::c_int;
                                    while GA_AN < atomnum {
                                        'port_c_scope_21203: {
                                            printf(
                                                b"read GA_AN=%4d\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                GA_AN,
                                            );
                                            sprintf(
                                                &raw mut keyword as *mut ::core::ffi::c_char,
                                                b"<AN%dAN%d\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                GA_AN + 1 as ::core::ffi::c_int,
                                                spin,
                                            );
                                            fp = input_find(
                                                &raw mut keyword as *mut ::core::ffi::c_char,
                                            );
                                            if fp != NULL.cast() {
                                                'port_c_scope_21208: {
                                                    wanA = *WhatSpecies.offset(GA_AN as isize);
                                                    tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                    fscanf(
                                                        fp,
                                                        b"%d\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        (*CGlobals::Msize1.offset(spin as isize))
                                                            .offset(GA_AN as isize)
                                                            as *mut ::core::ffi::c_int,
                                                    );
                                                    let fresh12 = &raw mut *(*CGlobals::EigenE
                                                        .offset(spin as isize))
                                                    .offset(GA_AN as isize);
                                                    *fresh12 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    *(*CGlobals::Msize1
                                                                        .offset(spin as isize))
                                                                    .offset(GA_AN as isize)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    let fresh13 = &raw mut *(*CGlobals::PDOS
                                                        .offset(spin as isize))
                                                    .offset(GA_AN as isize);
                                                    *fresh13 = malloc(
                                                        (::core::mem::size_of::<
                                                            *mut ::core::ffi::c_double,
                                                        >(
                                                        )
                                                            as size_t)
                                                            .wrapping_mul(
                                                                *(*CGlobals::Msize1
                                                                    .offset(spin as isize))
                                                                .offset(GA_AN as isize)
                                                                    as size_t,
                                                            ),
                                                    )
                                                        as *mut *mut ::core::ffi::c_double;
                                                    'port_c_scope_21230: {
                                                        n = 0 as ::core::ffi::c_int;
                                                        while n < *(*CGlobals::Msize1
                                                            .offset(spin as isize))
                                                        .offset(GA_AN as isize)
                                                        {
                                                            'port_c_scope_21272: {
                                                                let fresh14 =
                                                                    &raw mut *(*(*CGlobals::PDOS
                                                                        .offset(spin as isize))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(n as isize);
                                                                *fresh14 = malloc(
                                                                    (::core::mem::size_of::<
                                                                        ::core::ffi::c_double,
                                                                    >(
                                                                    )
                                                                        as size_t)
                                                                        .wrapping_mul(
                                                                            tnoA as size_t,
                                                                        ),
                                                                )
                                                                    as *mut ::core::ffi::c_double;
                                                                fscanf(
                                                                    fp,
                                                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    &raw mut j,
                                                                );
                                                                fscanf(
                                                                    fp,
                                                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    (*(*CGlobals::EigenE.offset(spin as isize)).offset(GA_AN as isize))
                                                                        .offset(n as isize) as *mut ::core::ffi::c_double,
                                                                );
                                                                *(*(*CGlobals::EigenE
                                                                    .offset(spin as isize))
                                                                .offset(GA_AN as isize))
                                                                .offset(n as isize) =
                                                                    *(*(*CGlobals::EigenE
                                                                        .offset(spin as isize))
                                                                    .offset(GA_AN as isize))
                                                                    .offset(n as isize)
                                                                        - ChemP;
                                                                'port_c_scope_21277: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tnoA {
                                                                        'port_c_scope_21281: {
                                                                            fscanf(
                                                                                fp,
                                                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                                                (*(*(*CGlobals::PDOS.offset(spin as isize)).offset(GA_AN as isize))
                                                                                    .offset(n as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_double,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            n += 1;
                                                        }
                                                    }
                                                    sprintf(
                                                        &raw mut keyword
                                                            as *mut ::core::ffi::c_char,
                                                        b"AN%dAN%d>\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        GA_AN + 1 as ::core::ffi::c_int,
                                                        spin,
                                                    );
                                                    if input_last(
                                                        &raw mut keyword
                                                            as *mut ::core::ffi::c_char,
                                                    ) == 0
                                                    {
                                                        'port_c_scope_21234: {
                                                            printf(
                                                                b"format error near AN%dAN>\n\0"
                                                                    as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                GA_AN + 1 as ::core::ffi::c_int,
                                                            );
                                                            exit(10 as ::core::ffi::c_int);
                                                        }
                                                    }
                                                }
                                            } else {
                                                'port_c_scope_21209: {
                                                    printf(
                                                        b"<AN%dAN is not found\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        GA_AN + 1 as ::core::ffi::c_int,
                                                    );
                                                    exit(10 as ::core::ffi::c_int);
                                                }
                                            }
                                        }
                                        GA_AN += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
            } else {
                'port_c_scope_20624: {
                    let fresh15 =
                        &raw mut *CGlobals::Msize1.offset(0 as ::core::ffi::c_int as isize);
                    *fresh15 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(atomnum as size_t),
                    ) as *mut ::core::ffi::c_int;
                    let fresh16 =
                        &raw mut *CGlobals::Msize1.offset(1 as ::core::ffi::c_int as isize);
                    *fresh16 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(atomnum as size_t),
                    ) as *mut ::core::ffi::c_int;
                    let fresh17 =
                        &raw mut *CGlobals::EigenE.offset(0 as ::core::ffi::c_int as isize);
                    *fresh17 = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(atomnum as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    let fresh18 =
                        &raw mut *CGlobals::EigenE.offset(1 as ::core::ffi::c_int as isize);
                    *fresh18 = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(atomnum as size_t),
                    ) as *mut *mut ::core::ffi::c_double;
                    let fresh19 = &raw mut *CGlobals::PDOS.offset(0 as ::core::ffi::c_int as isize);
                    *fresh19 = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(atomnum as size_t),
                    ) as *mut *mut *mut ::core::ffi::c_double;
                    let fresh20 = &raw mut *CGlobals::PDOS.offset(1 as ::core::ffi::c_int as isize);
                    *fresh20 = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(atomnum as size_t),
                    ) as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_20631: {
                        GA_AN = 0 as ::core::ffi::c_int;
                        while GA_AN < atomnum {
                            'port_c_scope_20635: {
                                printf(
                                    b"read GA_AN=%4d\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    GA_AN,
                                );
                                sprintf(
                                    &raw mut keyword as *mut ::core::ffi::c_char,
                                    b"<AN%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    GA_AN + 1 as ::core::ffi::c_int,
                                );
                                fp = input_find(&raw mut keyword as *mut ::core::ffi::c_char);
                                if fp != NULL.cast() {
                                    'port_c_scope_20640: {
                                        wanA = *WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                        fscanf(
                                            fp,
                                            b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                                            (*CGlobals::Msize1
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(GA_AN as isize)
                                                as *mut ::core::ffi::c_int,
                                            (*CGlobals::Msize1
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(GA_AN as isize)
                                                as *mut ::core::ffi::c_int,
                                        );
                                        let fresh21 = &raw mut *(*CGlobals::EigenE
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(GA_AN as isize);
                                        *fresh21 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    *(*CGlobals::Msize1
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        let fresh22 = &raw mut *(*CGlobals::EigenE
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(GA_AN as isize);
                                        *fresh22 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    *(*CGlobals::Msize1
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        let fresh23 = &raw mut *(*CGlobals::PDOS
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(GA_AN as isize);
                                        *fresh23 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    *(*CGlobals::Msize1
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        let fresh24 = &raw mut *(*CGlobals::PDOS
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(GA_AN as isize);
                                        *fresh24 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    *(*CGlobals::Msize1
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize)
                                                        as size_t,
                                                ),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_20664: {
                                            n = 0 as ::core::ffi::c_int;
                                            while n < *(*CGlobals::Msize1
                                                .offset(0 as ::core::ffi::c_int as isize))
                                            .offset(GA_AN as isize)
                                            {
                                                'port_c_scope_20705: {
                                                    let fresh25 = &raw mut *(*(*CGlobals::PDOS
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(n as isize);
                                                    *fresh25 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tnoA as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    let fresh26 = &raw mut *(*(*CGlobals::PDOS
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(n as isize);
                                                    *fresh26 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tnoA as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    fscanf(
                                                        fp,
                                                        b"%d\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut j,
                                                    );
                                                    fscanf(
                                                        fp,
                                                        b"%lf %lf\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        (*(*CGlobals::EigenE.offset(
                                                            0 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(n as isize)
                                                            as *mut ::core::ffi::c_double,
                                                        (*(*CGlobals::EigenE.offset(
                                                            1 as ::core::ffi::c_int as isize,
                                                        ))
                                                        .offset(GA_AN as isize))
                                                        .offset(n as isize)
                                                            as *mut ::core::ffi::c_double,
                                                    );
                                                    *(*(*CGlobals::EigenE.offset(
                                                        0 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(n as isize) = *(*(*CGlobals::EigenE
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(n as isize)
                                                        - ChemP;
                                                    *(*(*CGlobals::EigenE.offset(
                                                        1 as ::core::ffi::c_int as isize,
                                                    ))
                                                    .offset(GA_AN as isize))
                                                    .offset(n as isize) = *(*(*CGlobals::EigenE
                                                        .offset(1 as ::core::ffi::c_int as isize))
                                                    .offset(GA_AN as isize))
                                                    .offset(n as isize)
                                                        - ChemP;
                                                    'port_c_scope_20712: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < tnoA {
                                                            'port_c_scope_20716: {
                                                                fscanf(
                                                                    fp,
                                                                    b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                                    (*(*(*CGlobals::PDOS.offset(0 as ::core::ffi::c_int as isize))
                                                                        .offset(GA_AN as isize))
                                                                        .offset(n as isize))
                                                                        .offset(i as isize) as *mut ::core::ffi::c_double,
                                                                    (*(*(*CGlobals::PDOS.offset(1 as ::core::ffi::c_int as isize))
                                                                        .offset(GA_AN as isize))
                                                                        .offset(n as isize))
                                                                        .offset(i as isize) as *mut ::core::ffi::c_double,
                                                                );
                                                            }
                                                            i += 1;
                                                        }
                                                    }
                                                }
                                                n += 1;
                                            }
                                        }
                                        sprintf(
                                            &raw mut keyword as *mut ::core::ffi::c_char,
                                            b"AN%d>\0" as *const u8 as *const ::core::ffi::c_char,
                                            GA_AN + 1 as ::core::ffi::c_int,
                                        );
                                        if input_last(&raw mut keyword as *mut ::core::ffi::c_char)
                                            == 0
                                        {
                                            'port_c_scope_20668: {
                                                printf(
                                                    b"format error near AN%dAN>\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    GA_AN + 1 as ::core::ffi::c_int,
                                                );
                                                exit(10 as ::core::ffi::c_int);
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_20641: {
                                        printf(
                                            b"<AN%dAN is not found\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            GA_AN + 1 as ::core::ffi::c_int,
                                        );
                                        exit(10 as ::core::ffi::c_int);
                                    }
                                }
                            }
                            GA_AN += 1;
                        }
                    }
                }
            }
            input_close();
        }
    } else {
        'port_c_scope_19859: {
            fp = fopen(file_ev, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if fp == NULL.cast() {
                'port_c_scope_20584: {
                    #[cfg(xt3)]
                    crate::OpticalConductivityMain::setvbuf(
                        fp.cast(),
                        fp_buf.as_mut_ptr(),
                        crate::OpticalConductivityMain::_IOFBF,
                        fp_bsize as size_t,
                    );
                    printf(
                        b"cannot open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        file_ev,
                    );
                    exit(10 as ::core::ffi::c_int);
                }
            }
            N_ev = 7 as ::core::ffi::c_int;
            i = 0 as ::core::ffi::c_int;
            let fresh27 = i;
            i = i + 1;
            i_ev[fresh27 as usize] = SpinP_switch + 1 as ::core::ffi::c_int;
            let fresh28 = i;
            i = i + 1;
            i_ev[fresh28 as usize] = *Kgrid.offset(0 as ::core::ffi::c_int as isize);
            let fresh29 = i;
            i = i + 1;
            i_ev[fresh29 as usize] = *Kgrid.offset(1 as ::core::ffi::c_int as isize);
            let fresh30 = i;
            i = i + 1;
            i_ev[fresh30 as usize] = *Kgrid.offset(2 as ::core::ffi::c_int as isize);
            let fresh31 = i;
            i = i + 1;
            i_ev[fresh31 as usize] = atomnum;
            let fresh32 = i;
            i = i + 1;
            i_ev[fresh32 as usize] = Max_tnoA;
            let fresh33 = i;
            i = i + 1;
            i_ev[fresh33 as usize] = iemax - iemin + 1 as ::core::ffi::c_int;
            *ev = malloc_multidimarray(
                b"double\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                N_ev,
                &raw mut i_ev as *mut ::core::ffi::c_int,
            ) as *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
            fSD = malloc(
                (::core::mem::size_of::<::core::ffi::c_float>() as size_t)
                    .wrapping_mul(Max_tnoA as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut ::core::ffi::c_float;
            if NonCol == 0 as ::core::ffi::c_int {
                'port_c_scope_19889: {
                    'port_c_scope_20163: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *Kgrid.offset(0 as ::core::ffi::c_int as isize) {
                            'port_c_scope_20167: {
                                'port_c_scope_20168: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < *Kgrid.offset(1 as ::core::ffi::c_int as isize) {
                                        'port_c_scope_20172: {
                                            'port_c_scope_20173: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *Kgrid
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                {
                                                    'port_c_scope_20177: {
                                                        'port_c_scope_20178: {
                                                            spin = 0 as ::core::ffi::c_int;
                                                            while spin <= SpinP_switch {
                                                                'port_c_scope_20182: {
                                                                    'port_c_scope_20183: {
                                                                        ie = iemin;
                                                                        while ie <= iemax {
                                                                            'port_c_scope_20187: {
                                                                                fread(
                                                                                    &raw mut i_vec as *mut ::core::ffi::c_int
                                                                                        as *mut ::core::ffi::c_void,
                                                                                    ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                    3 as size_t,
                                                                                    fp,
                                                                                );
                                                                                ii = i_vec[0 as ::core::ffi::c_int as usize];
                                                                                jj = i_vec[1 as ::core::ffi::c_int as usize];
                                                                                kk = i_vec[2 as ::core::ffi::c_int as usize];
                                                                                'port_c_scope_20192: {
                                                                                    GA_AN = 0 as ::core::ffi::c_int;
                                                                                    while GA_AN
                                                                                        < atomnum
                                                                                    {
                                                                                        'port_c_scope_20288: {
                                                                                            wanA = *WhatSpecies.offset(GA_AN as isize);
                                                                                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                                                            fread(
                                                                                                fSD as *mut ::core::ffi::c_void,
                                                                                                ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                                                                                                tnoA as size_t,
                                                                                                fp,
                                                                                            );
                                                                                            'port_c_scope_20292: {
                                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_20296: {
                                                                                                        *(*(*(*(*(*(*(*ev).offset(spin as isize))
                                                                                                            .offset(ii as isize))
                                                                                                            .offset(jj as isize))
                                                                                                            .offset(kk as isize))
                                                                                                            .offset(GA_AN as isize))
                                                                                                            .offset(i1 as isize))
                                                                                                            .offset((ie - iemin) as isize) = *fSD.offset(i1 as isize)
                                                                                                            as ::core::ffi::c_double;
                                                                                                    }
                                                                                                    i1 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        GA_AN += 1;
                                                                                    }
                                                                                }
                                                                                sum = 0.0f64;
                                                                                'port_c_scope_20194: {
                                                                                    GA_AN = 0 as ::core::ffi::c_int;
                                                                                    while GA_AN
                                                                                        < atomnum
                                                                                    {
                                                                                        'port_c_scope_20198: {
                                                                                            wanA = *WhatSpecies.offset(GA_AN as isize);
                                                                                            tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                                                            'port_c_scope_20201: {
                                                                                                i1 = 0 as ::core::ffi::c_int;
                                                                                                while i1 <= tnoA - 1 as ::core::ffi::c_int {
                                                                                                    'port_c_scope_20205: {
                                                                                                        sum
                                                                                                            += *(*(*(*(*(*(*(*ev).offset(spin as isize))
                                                                                                                .offset(ii as isize))
                                                                                                                .offset(jj as isize))
                                                                                                                .offset(kk as isize))
                                                                                                                .offset(GA_AN as isize))
                                                                                                                .offset(i1 as isize))
                                                                                                                .offset((ie - iemin) as isize);
                                                                                                    }
                                                                                                    i1 += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        GA_AN += 1;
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
                }
            } else {
                'port_c_scope_19890: {
                    'port_c_scope_19891: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *Kgrid.offset(0 as ::core::ffi::c_int as isize) {
                            'port_c_scope_19895: {
                                'port_c_scope_19896: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < *Kgrid.offset(1 as ::core::ffi::c_int as isize) {
                                        'port_c_scope_19900: {
                                            'port_c_scope_19901: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *Kgrid
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                {
                                                    'port_c_scope_19905: {
                                                        'port_c_scope_19906: {
                                                            ie = iemin;
                                                            while ie <= iemax {
                                                                'port_c_scope_19910: {
                                                                    fread(
                                                                        &raw mut i_vec as *mut ::core::ffi::c_int
                                                                            as *mut ::core::ffi::c_void,
                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                        3 as size_t,
                                                                        fp,
                                                                    );
                                                                    ii = i_vec[0
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                                    jj = i_vec[1
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                                    kk = i_vec[2
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                                    'port_c_scope_19915: {
                                                                        GA_AN =
                                                                            0 as ::core::ffi::c_int;
                                                                        while GA_AN < atomnum {
                                                                            'port_c_scope_19919: {
                                                                                wanA = *WhatSpecies.offset(GA_AN as isize);
                                                                                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                                                                                fread(
                                                                                    fSD as *mut ::core::ffi::c_void,
                                                                                    ::core::mem::size_of::<::core::ffi::c_float>() as size_t,
                                                                                    (2 as ::core::ffi::c_int * tnoA) as size_t,
                                                                                    fp,
                                                                                );
                                                                                'port_c_scope_19923: {
                                                                                    i1 = 0 as ::core::ffi::c_int;
                                                                                    while i1 < tnoA
                                                                                    {
                                                                                        'port_c_scope_19993: {
                                                                                            *(*(*(*(*(*(*(*ev).offset(0 as ::core::ffi::c_int as isize))
                                                                                                .offset(ii as isize))
                                                                                                .offset(jj as isize))
                                                                                                .offset(kk as isize))
                                                                                                .offset(GA_AN as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset((ie - iemin) as isize) = *fSD.offset(i1 as isize)
                                                                                                as ::core::ffi::c_double;
                                                                                        }
                                                                                        i1 += 1;
                                                                                    }
                                                                                }
                                                                                'port_c_scope_19924: {
                                                                                    i1 = 0 as ::core::ffi::c_int;
                                                                                    while i1 < tnoA
                                                                                    {
                                                                                        'port_c_scope_19928: {
                                                                                            *(*(*(*(*(*(*(*ev).offset(1 as ::core::ffi::c_int as isize))
                                                                                                .offset(ii as isize))
                                                                                                .offset(jj as isize))
                                                                                                .offset(kk as isize))
                                                                                                .offset(GA_AN as isize))
                                                                                                .offset(i1 as isize))
                                                                                                .offset((ie - iemin) as isize) = *fSD
                                                                                                .offset((tnoA + i1) as isize) as ::core::ffi::c_double;
                                                                                        }
                                                                                        i1 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            GA_AN += 1;
                                                                        }
                                                                    }
                                                                }
                                                                ie += 1;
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
                }
            }
            free(fSD as *mut ::core::ffi::c_void);
            fclose(fp);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn input_main(
    mut mode: ::core::ffi::c_int,
    mut Kgrid: *mut ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut method: *mut ::core::ffi::c_int,
    mut todo: *mut ::core::ffi::c_int,
    mut gaussian: *mut ::core::ffi::c_double,
    mut pdos_n: *mut ::core::ffi::c_int,
    mut pdos_atoms: *mut *mut ::core::ffi::c_int,
) {
    let mut buf: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut buf2: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut i: ::core::ffi::c_int = 0;
    if mode == 5 as ::core::ffi::c_int {
        'port_c_scope_21999: {
            printf(
                b"The input data caluculated by the divide-conquer method\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"Gaussian Broadening is employed\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            *method = 2 as ::core::ffi::c_int;
        }
    } else if mode == 6 as ::core::ffi::c_int {
        'port_c_scope_22002: {
            printf(
                b"The input data caluculated by the NEGF method\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            *method = 4 as ::core::ffi::c_int;
        }
    } else if mode == 7 as ::core::ffi::c_int {
        'port_c_scope_22005: {
            printf(
                b"The input data caluculated by the Gaussian broadening method\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            *method = 4 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_22006: {
            if *Kgrid.offset(0 as ::core::ffi::c_int as isize) == 1 as ::core::ffi::c_int
                && *Kgrid.offset(1 as ::core::ffi::c_int as isize) == 1 as ::core::ffi::c_int
                && *Kgrid.offset(2 as ::core::ffi::c_int as isize) == 1 as ::core::ffi::c_int
            {
                'port_c_scope_22009: {
                    printf(
                        b"Kgrid= 1 1 1 => Gaussian Broadening is employed\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    *method = 2 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_22010: {
                    printf(
                        b"Which method do you use?, Tetrahedron(1), Gaussian Broadening(2)\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fgets(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        1000 as ::core::ffi::c_int,
                        CGlobals::stdin,
                    );
                    sscanf(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                        method,
                    );
                }
            }
        }
    }
    if *method == 2 as ::core::ffi::c_int {
        'port_c_scope_21954: {
            printf(
                b"Please input a value of gaussian (double) (eV)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                gaussian,
            );
            *gaussian = *gaussian / eV2Hartree;
        }
    }
    printf(b"Do you want Dos(1) or PDos(2)?\n\0" as *const u8 as *const ::core::ffi::c_char);
    fgets(
        &raw mut buf as *mut ::core::ffi::c_char,
        1000 as ::core::ffi::c_int,
        CGlobals::stdin,
    );
    sscanf(
        &raw mut buf as *mut ::core::ffi::c_char,
        b"%d\0" as *const u8 as *const ::core::ffi::c_char,
        todo,
    );
    if *todo == 2 as ::core::ffi::c_int {
        'port_c_scope_21675: {
            printf(
                b"\nNumber of atoms=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                atomnum,
            );
            if atomnum == 1 as ::core::ffi::c_int {
                'port_c_scope_21726: {
                    *pdos_atoms = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(1 as size_t),
                    ) as *mut ::core::ffi::c_int;
                    *pdos_n = 1 as ::core::ffi::c_int;
                    *(*pdos_atoms).offset(0 as ::core::ffi::c_int as isize) =
                        1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_21727: {
                    printf(
                        b"Which atoms for PDOS : (1,...,%d), e.g. 1 2\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        atomnum,
                    );
                    fgets(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        1000 as ::core::ffi::c_int,
                        CGlobals::stdin,
                    );
                    strcpy(
                        &raw mut buf2 as *mut ::core::ffi::c_char,
                        &raw mut buf as *mut ::core::ffi::c_char,
                    );
                    *pdos_n = 0 as ::core::ffi::c_int;
                    c = strtok(
                        &raw mut buf as *mut ::core::ffi::c_char,
                        b" \0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    while !c.is_null() {
                        'port_c_scope_21811: {
                            if sscanf(
                                c,
                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut i,
                            ) == 1 as ::core::ffi::c_int
                            {
                                *pdos_n += 1;
                            }
                            c = strtok(
                                NULL.cast(),
                                b" \0" as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    *pdos_atoms = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(*pdos_n as size_t),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_21735: {
                        c = strtok(
                            &raw mut buf2 as *mut ::core::ffi::c_char,
                            b" \0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        i = 0 as ::core::ffi::c_int;
                        while i < *pdos_n {
                            'port_c_scope_21739: {
                                sscanf(
                                    c,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*pdos_atoms).offset(i as isize) as *mut ::core::ffi::c_int,
                                );
                            }
                            c = strtok(
                                NULL.cast(),
                                b" \0" as *const u8 as *const ::core::ffi::c_char,
                            );
                            i += 1;
                        }
                    }
                }
            }
            printf(
                b"pdos_n=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                *pdos_n,
            );
            'port_c_scope_21679: {
                i = 0 as ::core::ffi::c_int;
                while i < *pdos_n {
                    'port_c_scope_21689: {
                        printf(
                            b"%d \0" as *const u8 as *const ::core::ffi::c_char,
                            *(*pdos_atoms).offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stdin: *mut FILE;
    }
    #[no_mangle]
    pub static mut EigenE: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut PDOS: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut Msize1: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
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

pub const fp_bsize: ::core::ffi::c_int = 1048576;

#[allow(unused_macros)]
macro_rules! BINARYWRITE {
    () => {};
}
#[repr(C)]
pub struct DCOMPLEX {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type dcomplex = DCOMPLEX;
