// Original source: source/spectra.c.
// /**********************************************************************
//   spectra.c
//
//    spectra.c is a program which calculates a smeared spectrum from
//    excited energies and intensities.
//
//       Usage:
//
//          ./spectra input output
//
//   Log of spectra.c:
//
//      16/Apr./2020  Released by T. Ozaki
//
// ***********************************************************************/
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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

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
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    if argc != 3 as ::core::ffi::c_int {
        'port_c_scope_4811: {
            printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(b"  ./spectra input output\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    }
    let _ = *argv.offset(1 as ::core::ffi::c_int as isize);
    #[allow(useless_ptr_null_checks)]
    if !(b".xanes\0" as *const u8 as *const ::core::ffi::c_char).is_null() {
        XANES(argc, argv);
    }
    return 0;
}
pub unsafe extern "C" fn XANES(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) {
    let mut num: ::core::ffi::c_int = 0;
    let mut num_mesh: ::core::ffi::c_int = 2001 as ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut jmin: ::core::ffi::c_int = 0;
    let mut jmax: ::core::ffi::c_int = 0;
    let mut Num_XANES_Out: ::core::ffi::c_int = 0;
    let mut tmp0: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut tmp4: ::core::ffi::c_double = 0.;
    let mut tmp5: ::core::ffi::c_double = 0.;
    let mut rEx: ::core::ffi::c_double = 0.;
    let mut rEy: ::core::ffi::c_double = 0.;
    let mut rEz: ::core::ffi::c_double = 0.;
    let mut iEx: ::core::ffi::c_double = 0.;
    let mut iEy: ::core::ffi::c_double = 0.;
    let mut iEz: ::core::ffi::c_double = 0.;
    let mut XANES_Out: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut XANES_Spec: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut e: ::core::ffi::c_double = 0.;
    let mut px: ::core::ffi::c_double = 0.;
    let mut py: ::core::ffi::c_double = 0.;
    let mut pz: ::core::ffi::c_double = 0.;
    let mut rx: ::core::ffi::c_double = 0.;
    let mut ry: ::core::ffi::c_double = 0.;
    let mut rz: ::core::ffi::c_double = 0.;
    let mut ix: ::core::ffi::c_double = 0.;
    let mut iy: ::core::ffi::c_double = 0.;
    let mut iz: ::core::ffi::c_double = 0.;
    let mut f: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut E: ::core::ffi::c_double = 0.;
    let mut E0: ::core::ffi::c_double = 0.;
    let mut Emin: ::core::ffi::c_double = 0.;
    let mut Emax: ::core::ffi::c_double = 0.;
    let mut dE: ::core::ffi::c_double = 0.;
    let mut gwidth: ::core::ffi::c_double = 0.;
    let mut ctmp: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut buf: [::core::ffi::c_char; 1000] = [0; 1000];
    fp1 = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast::<FILE>() {
        'port_c_scope_3361: {
            fgets(
                &raw mut ctmp as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                fp1,
            );
            fgets(
                &raw mut ctmp as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                fp1,
            );
            fgets(
                &raw mut ctmp as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                fp1,
            );
            num = 0 as ::core::ffi::c_int;
            while fgets(
                &raw mut ctmp as *mut ::core::ffi::c_char,
                ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as ::core::ffi::c_int,
                fp1,
            ) != NULL.cast::<::core::ffi::c_char>()
            {
                'port_c_scope_4713: {
                    num += 1;
                }
            }
            fclose(fp1);
            Num_XANES_Out = num;
            XANES_Out = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(num as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3384: {
                i = 0 as ::core::ffi::c_int;
                while i < num {
                    'port_c_scope_4668: {
                        let fresh0 = &raw mut *XANES_Out.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(10 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            XANES_Spec = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(num_mesh as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3386: {
                i = 0 as ::core::ffi::c_int;
                while i < num_mesh {
                    'port_c_scope_4605: {
                        let fresh1 = &raw mut *XANES_Spec.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(6 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_4607: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 6 as ::core::ffi::c_int {
                                'port_c_scope_4611: {
                                    *(*XANES_Spec.offset(i as isize)).offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fp1 = fopen(
                *argv.offset(1 as ::core::ffi::c_int as isize),
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp1 != NULL.cast::<FILE>() {
                'port_c_scope_4395: {
                    fgets(
                        &raw mut ctmp as *mut ::core::ffi::c_char,
                        1000 as ::core::ffi::c_int,
                        fp1,
                    );
                    fgets(
                        &raw mut ctmp as *mut ::core::ffi::c_char,
                        1000 as ::core::ffi::c_int,
                        fp1,
                    );
                    fgets(
                        &raw mut ctmp as *mut ::core::ffi::c_char,
                        1000 as ::core::ffi::c_int,
                        fp1,
                    );
                    num = 0 as ::core::ffi::c_int;
                    'port_spectra_read_rows: while fgets(
                        &raw mut ctmp as *mut ::core::ffi::c_char,
                        ::core::mem::size_of::<[::core::ffi::c_char; 4096]>() as ::core::ffi::c_int,
                        fp1,
                    ) != NULL.cast::<::core::ffi::c_char>()
                    {
                        'port_c_scope_4409: {
                            let mut p: *mut ::core::ffi::c_char =
                                &raw mut ctmp as *mut ::core::ffi::c_char;
                            while *p as ::core::ffi::c_int == ' ' as i32
                                || *p as ::core::ffi::c_int == '\t' as i32
                                || *p as ::core::ffi::c_int == '\r' as i32
                            {
                                p = p.offset(1);
                            }
                            if *p as ::core::ffi::c_int == '\0' as i32
                                || *p as ::core::ffi::c_int == '\n' as i32
                            {
                                continue 'port_spectra_read_rows;
                            }
                            let mut idx: ::core::ffi::c_int = 0;
                            let mut e: ::core::ffi::c_double = 0.;
                            let mut px: ::core::ffi::c_double = 0.;
                            let mut py: ::core::ffi::c_double = 0.;
                            let mut pz: ::core::ffi::c_double = 0.;
                            if sscanf(
                                p,
                                b"%d %lf %lf %lf %lf %lf\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut idx,
                                &raw mut e,
                                &raw mut px,
                                &raw mut py,
                                &raw mut pz,
                            ) == 5 as ::core::ffi::c_int
                            {
                                'port_c_scope_4417: {
                                    *(*XANES_Out.offset(num as isize))
                                        .offset(0 as ::core::ffi::c_int as isize) = e;
                                    *(*XANES_Out.offset(num as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) = px;
                                    *(*XANES_Out.offset(num as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) = py;
                                    *(*XANES_Out.offset(num as isize))
                                        .offset(3 as ::core::ffi::c_int as isize) = pz;
                                    num += 1;
                                }
                            } else {
                                'port_c_scope_4418: {}
                            }
                        }
                    }
                    fclose(fp1);
                }
            }
            Emin = 1.0e+10f64;
            Emax = -1.0e+10f64;
            'port_c_scope_3390: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_XANES_Out {
                    'port_c_scope_4328: {
                        if *(*XANES_Out.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                            < Emin
                        {
                            Emin = *(*XANES_Out.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                        if *(*XANES_Out.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                            > Emax
                        {
                            Emax = *(*XANES_Out.offset(i as isize))
                                .offset(0 as ::core::ffi::c_int as isize);
                        }
                    }
                    i += 1;
                }
            }
            printf(
                b"Please input the real part of the electric field vector: (e.g., 1.0 0.0 1.0)\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut rEx,
                &raw mut rEy,
                &raw mut rEz,
            );
            printf(
                b"Please input the imaginary part of the electric field vector (e.g., 0.0 0.0 0.0)\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut iEx,
                &raw mut iEy,
                &raw mut iEz,
            );
            printf(
                b"Please input a value of gaussian width (eV)\n\0" as *const u8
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
                &raw mut gwidth,
            );
            if 0 as ::core::ffi::c_int != 0 {
                'port_c_scope_4203: {
                    printf(
                        b"rEx=%15.12f rEy=%15.12f rEz=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        rEx,
                        rEy,
                        rEz,
                    );
                    printf(
                        b"iEx=%15.12f iEy=%15.12f iEz=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        iEx,
                        iEy,
                        iEz,
                    );
                    printf(
                        b"gwidth=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        gwidth,
                    );
                }
            }
            tmp0 = 1.0f64
                / sqrt(rEx * rEx + iEx * iEx + rEy * rEy + iEy * iEy + rEz * rEz + iEz * iEz);
            rEx = tmp0 * rEx;
            rEy = tmp0 * rEy;
            rEz = tmp0 * rEz;
            iEx = tmp0 * iEx;
            iEy = tmp0 * iEy;
            iEz = tmp0 * iEz;
            if 0 as ::core::ffi::c_int != 0 {
                'port_c_scope_4073: {
                    printf(
                        b"rEx=%15.12f rEy=%15.12f rEz=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        rEx,
                        rEy,
                        rEz,
                    );
                    printf(
                        b"iEx=%15.12f iEy=%15.12f iEz=%15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        iEx,
                        iEy,
                        iEz,
                    );
                    printf(
                        b"gwidth=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        gwidth,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            Emin -= 4.0f64 * gwidth;
            Emax += 4.0f64 * gwidth;
            dE = (Emax - Emin) / (num_mesh - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
            'port_c_scope_3412: {
                i = 0 as ::core::ffi::c_int;
                while i < num_mesh {
                    'port_c_scope_4016: {
                        *(*XANES_Spec.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize) =
                            Emin + i as ::core::ffi::c_double * dE;
                    }
                    i += 1;
                }
            }
            'port_c_scope_3413: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_XANES_Out {
                    'port_c_scope_3630: {
                        E0 = *(*XANES_Out.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize);
                        jmin = ((E0 - 4.0f64 * gwidth - Emin) / dE) as ::core::ffi::c_int;
                        jmax = ((E0 + 4.0f64 * gwidth - Emin) / dE) as ::core::ffi::c_int;
                        if jmin < 0 as ::core::ffi::c_int {
                            jmin = 0 as ::core::ffi::c_int;
                        }
                        if (num_mesh - 1 as ::core::ffi::c_int) < jmax {
                            jmax = num_mesh - 1 as ::core::ffi::c_int;
                        }
                        'port_c_scope_3636: {
                            j = jmin;
                            while j <= jmax {
                                'port_c_scope_3640: {
                                    x = (*(*XANES_Spec.offset(j as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        - E0)
                                        / gwidth;
                                    f = exp(-x * x);
                                    e = *(*XANES_Spec.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        / eV2Hartree;
                                    px = *(*XANES_Out.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                    py = *(*XANES_Out.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                    pz = *(*XANES_Out.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize);
                                    rx = px * rEx;
                                    ry = py * rEy;
                                    rz = pz * rEz;
                                    ix = px * iEx;
                                    iy = py * iEy;
                                    iz = pz * iEz;
                                    tmp1 = rx + ry + rz;
                                    tmp2 = ix + iy + iz;
                                    tmp3 = tmp1 * tmp1 + tmp2 * tmp2;
                                    *(*XANES_Spec.offset(j as isize))
                                        .offset(1 as ::core::ffi::c_int as isize) +=
                                        2.0f64 * f * tmp3 / e;
                                    *(*XANES_Spec.offset(j as isize))
                                        .offset(2 as ::core::ffi::c_int as isize) +=
                                        2.0f64 * f * px * px / e;
                                    *(*XANES_Spec.offset(j as isize))
                                        .offset(3 as ::core::ffi::c_int as isize) +=
                                        2.0f64 * f * py * py / e;
                                    *(*XANES_Spec.offset(j as isize))
                                        .offset(4 as ::core::ffi::c_int as isize) +=
                                        2.0f64 * f * pz * pz / e;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            fp2 = fopen(
                *argv.offset(2 as ::core::ffi::c_int as isize),
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp2 != NULL.cast::<FILE>() {
                'port_c_scope_3486: {
                    fprintf(
                        fp2,
                        b"# 1: Energy (eV)\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"# 2: Oscillator strength for the given E\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"# 3: x-component of oscillator strength, px^2/delta_E\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"# 4: y-component of oscillator strength, py^2/delta_E\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"# 5: z-component of oscillator strength, pz^2/delta_E\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    'port_c_scope_3492: {
                        i = 0 as ::core::ffi::c_int;
                        while i < num_mesh {
                            'port_c_scope_3504: {
                                fprintf(
                                    fp2,
                                    b"%15.12f %15.12f %15.12f %15.12f %15.12f\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *(*XANES_Spec.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize),
                                    *(*XANES_Spec.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*XANES_Spec.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*XANES_Spec.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize),
                                    *(*XANES_Spec.offset(i as isize))
                                        .offset(4 as ::core::ffi::c_int as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    fclose(fp2);
                }
            }
            'port_c_scope_3415: {
                i = 0 as ::core::ffi::c_int;
                while i < num_mesh {
                    'port_c_scope_3463: {
                        free(*XANES_Spec.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(XANES_Spec as *mut ::core::ffi::c_void);
            'port_c_scope_3417: {
                i = 0 as ::core::ffi::c_int;
                while i < num {
                    'port_c_scope_3431: {
                        free(*XANES_Out.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(XANES_Out as *mut ::core::ffi::c_void);
        }
    } else {
        'port_c_scope_3362: {
            printf(
                b"error in scanfing %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stdin: *mut FILE;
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
