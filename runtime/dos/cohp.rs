// Original source: source/cohp.c.
// /**********************************************************************
//   cohp.c:
//
//     cohp.c is a program to post-process a .cohp file to calculate
//     COHP (Crystal Orbital Hamilton Population) and
//     COOP (Crystal Orbital Overlap Population).
//
//     Usage:  ./cohp Cgra.cohp
//
//   Log of cohp.c:
//
//      02/Oct./2022  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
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
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn index(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int) -> *mut ::core::ffi::c_char;
    fn rindex(__s: *const ::core::ffi::c_char, __c: ::core::ffi::c_int)
        -> *mut ::core::ffi::c_char;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn OrderE0(e: *mut ::core::ffi::c_double, n: ::core::ffi::c_int);
    fn ATM_Dos(
        et: *mut ::core::ffi::c_double,
        e: *mut ::core::ffi::c_double,
        dos: *mut ::core::ffi::c_double,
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
    let mut file_cohp: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut SpinP_switch: ::core::ffi::c_int = 0;
    let mut NumES: ::core::ffi::c_int = 0;
    let mut COHP_num_pairs: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut ko: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut ::core::ffi::c_double>();
    let mut COHP: *mut *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut COOP: *mut *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double>();
    let mut spin: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut method: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut Numk1: ::core::ffi::c_int = 0;
    let mut Numk2: ::core::ffi::c_int = 0;
    let mut Numk3: ::core::ffi::c_int = 0;
    let mut GA_COHP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut GB_COHP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tnoA_COHP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tnoB_COHP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut l1_COHP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut l2_COHP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut l3_COHP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut gaussian: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut buf: [::core::ffi::c_char; 2000] = [0; 2000];
    let mut buf2: [::core::ffi::c_char; 2000] = [0; 2000];
    let mut nfac: ::core::ffi::c_double = 0.;
    let mut emin: ::core::ffi::c_double = 0.;
    let mut emax: ::core::ffi::c_double = 0.;
    let mut de: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut coe: ::core::ffi::c_double = 0.;
    let mut Solver: ::core::ffi::c_int = 0;
    let mut basename: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fp_cohp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut Dos_N: ::core::ffi::c_int = 0;
    let mut ChemP: ::core::ffi::c_double = 0.;
    file_cohp = *argv.offset(1 as ::core::ffi::c_int as isize);
    fp_cohp = fopen(file_cohp, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp_cohp.is_null() {
        'port_c_scope_8877: {
            printf(
                b"%s cannot be found.\n\0" as *const u8 as *const ::core::ffi::c_char,
                file_cohp,
            );
        }
    } else {
        'port_c_scope_8878: {
            fread(
                &raw mut Solver as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            if show_flag != 0 {
                printf(
                    b"Solver=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    Solver,
                );
            }
            fread(
                &raw mut SpinP_switch as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            if show_flag != 0 {
                printf(
                    b"SpinP_switch=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    SpinP_switch,
                );
            }
            if SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_10309: {
                    printf(
                        b"NC-DFT is not supported.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            fread(
                &raw mut Numk1 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            fread(
                &raw mut Numk2 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            fread(
                &raw mut Numk3 as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            if show_flag != 0 {
                'port_c_scope_10259: {
                    printf(
                        b"Numk1=%2d Numk2=%2d Numk3=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        Numk1,
                        Numk2,
                        Numk3,
                    );
                }
            }
            fread(
                &raw mut NumES as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            if show_flag != 0 {
                printf(
                    b"NumES=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    NumES,
                );
            }
            fread(
                &raw mut COHP_num_pairs as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            if show_flag != 0 {
                printf(
                    b"COHP_num_pairs=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    COHP_num_pairs,
                );
            }
            fread(
                &raw mut ChemP as *mut ::core::ffi::c_void,
                ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                1 as size_t,
                fp_cohp,
            );
            if show_flag != 0 {
                printf(
                    b"ChemP=%15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
                    ChemP,
                );
            }
            GA_COHP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            GB_COHP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            tnoA_COHP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            tnoB_COHP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            l1_COHP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            l2_COHP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            l3_COHP = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            ko = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(Numk1 as size_t),
            ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8902: {
                k1 = 0 as ::core::ffi::c_int;
                while k1 < Numk1 {
                    'port_c_scope_9961: {
                        let fresh6 = &raw mut *ko.offset(k1 as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(Numk2 as size_t),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_9963: {
                            k2 = 0 as ::core::ffi::c_int;
                            while k2 < Numk2 {
                                'port_c_scope_9967: {
                                    let fresh7 =
                                        &raw mut *(*ko.offset(k1 as isize)).offset(k2 as isize);
                                    *fresh7 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(Numk3 as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_9969: {
                                        k3 = 0 as ::core::ffi::c_int;
                                        while k3 < Numk3 {
                                            'port_c_scope_9973: {
                                                let fresh8 = &raw mut *(*(*ko.offset(k1 as isize))
                                                    .offset(k2 as isize))
                                                .offset(k3 as isize);
                                                *fresh8 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (SpinP_switch + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_9975: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin
                                                        < SpinP_switch + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_9979: {
                                                            let fresh9 = &raw mut *(*(*(*ko
                                                                .offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                            .offset(k3 as isize))
                                                            .offset(spin as isize);
                                                            *fresh9 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(NumES as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                        }
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            k3 += 1;
                                        }
                                    }
                                }
                                k2 += 1;
                            }
                        }
                    }
                    k1 += 1;
                }
            }
            COHP = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double>()
                    as size_t)
                    .wrapping_mul(Numk1 as size_t),
            ) as *mut *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
            COOP = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double>()
                    as size_t)
                    .wrapping_mul(Numk1 as size_t),
            ) as *mut *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_8905: {
                k1 = 0 as ::core::ffi::c_int;
                while k1 < Numk1 {
                    'port_c_scope_8909: {
                        let fresh10 = &raw mut *COHP.offset(k1 as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<
                                *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            >() as size_t)
                                .wrapping_mul(Numk2 as size_t),
                        )
                            as *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                        let fresh11 = &raw mut *COOP.offset(k1 as isize);
                        *fresh11 = malloc(
                            (::core::mem::size_of::<
                                *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            >() as size_t)
                                .wrapping_mul(Numk2 as size_t),
                        )
                            as *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_8912: {
                            k2 = 0 as ::core::ffi::c_int;
                            while k2 < Numk2 {
                                'port_c_scope_8916: {
                                    let fresh12 =
                                        &raw mut *(*COHP.offset(k1 as isize)).offset(k2 as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<
                                            *mut *mut *mut *mut *mut ::core::ffi::c_double,
                                        >() as size_t)
                                            .wrapping_mul(Numk3 as size_t),
                                    )
                                        as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                    let fresh13 =
                                        &raw mut *(*COOP.offset(k1 as isize)).offset(k2 as isize);
                                    *fresh13 = malloc(
                                        (::core::mem::size_of::<
                                            *mut *mut *mut *mut *mut ::core::ffi::c_double,
                                        >() as size_t)
                                            .wrapping_mul(Numk3 as size_t),
                                    )
                                        as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_8919: {
                                        k3 = 0 as ::core::ffi::c_int;
                                        while k3 < Numk3 {
                                            'port_c_scope_8923: {
                                                let fresh14 = &raw mut *(*(*COHP
                                                    .offset(k1 as isize))
                                                .offset(k2 as isize))
                                                .offset(k3 as isize);
                                                *fresh14 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut *mut *mut *mut ::core::ffi::c_double,
                                                    >() as size_t)
                                                        .wrapping_mul(
                                                            (SpinP_switch + 1 as ::core::ffi::c_int) as size_t,
                                                        ),
                                                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                                let fresh15 = &raw mut *(*(*COOP
                                                    .offset(k1 as isize))
                                                .offset(k2 as isize))
                                                .offset(k3 as isize);
                                                *fresh15 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut *mut *mut *mut ::core::ffi::c_double,
                                                    >() as size_t)
                                                        .wrapping_mul(
                                                            (SpinP_switch + 1 as ::core::ffi::c_int) as size_t,
                                                        ),
                                                ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_8926: {
                                                    spin = 0 as ::core::ffi::c_int;
                                                    while spin <= SpinP_switch {
                                                        'port_c_scope_8930: {
                                                            let fresh16 = &raw mut *(*(*(*COHP
                                                                .offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                            .offset(k3 as isize))
                                                            .offset(spin as isize);
                                                            *fresh16 = malloc(
                                                                (::core::mem::size_of::<
                                                                    *mut *mut *mut ::core::ffi::c_double,
                                                                >() as size_t)
                                                                    .wrapping_mul(NumES as size_t),
                                                            ) as *mut *mut *mut *mut ::core::ffi::c_double;
                                                            let fresh17 = &raw mut *(*(*(*COOP
                                                                .offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                            .offset(k3 as isize))
                                                            .offset(spin as isize);
                                                            *fresh17 = malloc(
                                                                (::core::mem::size_of::<
                                                                    *mut *mut *mut ::core::ffi::c_double,
                                                                >() as size_t)
                                                                    .wrapping_mul(NumES as size_t),
                                                            ) as *mut *mut *mut *mut ::core::ffi::c_double;
                                                            'port_c_scope_8933: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < NumES {
                                                                    'port_c_scope_8937: {
                                                                        let fresh18 =
                                                                            &raw mut *(*(*(*(*COHP
                                                                                .offset(
                                                                                    k1 as isize,
                                                                                ))
                                                                            .offset(k2 as isize))
                                                                            .offset(k3 as isize))
                                                                            .offset(spin as isize))
                                                                            .offset(p as isize);
                                                                        *fresh18 = malloc(
                                                                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                                                                as size_t)
                                                                                .wrapping_mul(COHP_num_pairs as size_t),
                                                                        ) as *mut *mut *mut ::core::ffi::c_double;
                                                                        let fresh19 =
                                                                            &raw mut *(*(*(*(*COOP
                                                                                .offset(
                                                                                    k1 as isize,
                                                                                ))
                                                                            .offset(k2 as isize))
                                                                            .offset(k3 as isize))
                                                                            .offset(spin as isize))
                                                                            .offset(p as isize);
                                                                        *fresh19 = malloc(
                                                                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                                                                as size_t)
                                                                                .wrapping_mul(COHP_num_pairs as size_t),
                                                                        ) as *mut *mut *mut ::core::ffi::c_double;
                                                                        fread(
                                                                            &raw mut i as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                            1 as size_t,
                                                                            fp_cohp,
                                                                        );
                                                                        if i != spin {
                                                                            'port_c_scope_9633: {
                                                                                printf(
                                                                                    b"The data seems not to follow the regular format #1.\n\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                                exit(0 as ::core::ffi::c_int);
                                                                            }
                                                                        }
                                                                        fread(
                                                                            &raw mut i_vec as *mut ::core::ffi::c_int
                                                                                as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                            3 as size_t,
                                                                            fp_cohp,
                                                                        );
                                                                        if i_vec[0 as ::core::ffi::c_int as usize] != k1
                                                                            || i_vec[1 as ::core::ffi::c_int as usize] != k2
                                                                            || i_vec[2 as ::core::ffi::c_int as usize] != k3
                                                                        {
                                                                            'port_c_scope_9582: {
                                                                                printf(
                                                                                    b"The data seems not to follow the regular format #2.\n\0"
                                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                                );
                                                                                exit(0 as ::core::ffi::c_int);
                                                                            }
                                                                        }
                                                                        fread(
                                                                            (*(*(*(*ko.offset(k1 as isize)).offset(k2 as isize))
                                                                                .offset(k3 as isize))
                                                                                .offset(spin as isize))
                                                                                .offset(p as isize) as *mut ::core::ffi::c_double
                                                                                as *mut ::core::ffi::c_void,
                                                                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                            1 as size_t,
                                                                            fp_cohp,
                                                                        );
                                                                        if show_flag != 0 {
                                                                            printf(
                                                                                b"k1=%2d k2=%2d k3=%2d p=%2d ko=%15.12f\n\0" as *const u8
                                                                                    as *const ::core::ffi::c_char,
                                                                                k1,
                                                                                k2,
                                                                                k3,
                                                                                p,
                                                                                *(*(*(*(*ko.offset(k1 as isize)).offset(k2 as isize))
                                                                                    .offset(k3 as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(p as isize),
                                                                            );
                                                                        }
                                                                        'port_c_scope_8946: {
                                                                            i = 0 as ::core::ffi::c_int;
                                                                            while i < COHP_num_pairs
                                                                            {
                                                                                'port_c_scope_8950: {
                                                                                    fread(
                                                                                        &raw mut j as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    if i != j {
                                                                                        'port_c_scope_9474: {
                                                                                            printf(
                                                                                                b"The data seems not to follow the regular format #3.\n\0"
                                                                                                    as *const u8 as *const ::core::ffi::c_char,
                                                                                            );
                                                                                            exit(0 as ::core::ffi::c_int);
                                                                                        }
                                                                                    }
                                                                                    fread(
                                                                                        &raw mut GA_AN as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    fread(
                                                                                        &raw mut GB_AN as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    fread(
                                                                                        &raw mut tnoA as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    fread(
                                                                                        &raw mut tnoB as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    fread(
                                                                                        &raw mut l1 as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    fread(
                                                                                        &raw mut l2 as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    fread(
                                                                                        &raw mut l3 as *mut ::core::ffi::c_void,
                                                                                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                                                                        1 as size_t,
                                                                                        fp_cohp,
                                                                                    );
                                                                                    *GA_COHP
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ) = GA_AN;
                                                                                    *GB_COHP
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ) = GB_AN;
                                                                                    *tnoA_COHP
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ) = tnoA;
                                                                                    *tnoB_COHP
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ) = tnoB;
                                                                                    *l1_COHP
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ) = l1;
                                                                                    *l2_COHP
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ) = l2;
                                                                                    *l3_COHP
                                                                                        .offset(
                                                                                        i as isize,
                                                                                    ) = l3;
                                                                                    let fresh20 = &raw mut *(*(*(*(*(*COHP.offset(k1 as isize))
                                                                                        .offset(k2 as isize))
                                                                                        .offset(k3 as isize))
                                                                                        .offset(spin as isize))
                                                                                        .offset(p as isize))
                                                                                        .offset(i as isize);
                                                                                    *fresh20 = malloc(
                                                                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                                                            as size_t)
                                                                                            .wrapping_mul(tnoA as size_t),
                                                                                    ) as *mut *mut ::core::ffi::c_double;
                                                                                    let fresh21 = &raw mut *(*(*(*(*(*COOP.offset(k1 as isize))
                                                                                        .offset(k2 as isize))
                                                                                        .offset(k3 as isize))
                                                                                        .offset(spin as isize))
                                                                                        .offset(p as isize))
                                                                                        .offset(i as isize);
                                                                                    *fresh21 = malloc(
                                                                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                                                            as size_t)
                                                                                            .wrapping_mul(tnoA as size_t),
                                                                                    ) as *mut *mut ::core::ffi::c_double;
                                                                                    'port_c_scope_8969: {
                                                                                        j = 0 as ::core::ffi::c_int;
                                                                                        while j
                                                                                            < tnoA
                                                                                        {
                                                                                            'port_c_scope_8973: {
                                                                                                let fresh22 = &raw mut *(*(*(*(*(*(*COHP.offset(k1 as isize))
                                                                                                    .offset(k2 as isize))
                                                                                                    .offset(k3 as isize))
                                                                                                    .offset(spin as isize))
                                                                                                    .offset(p as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize);
                                                                                                *fresh22 = malloc(
                                                                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                                        .wrapping_mul(tnoB as size_t),
                                                                                                ) as *mut ::core::ffi::c_double;
                                                                                                let fresh23 = &raw mut *(*(*(*(*(*(*COOP.offset(k1 as isize))
                                                                                                    .offset(k2 as isize))
                                                                                                    .offset(k3 as isize))
                                                                                                    .offset(spin as isize))
                                                                                                    .offset(p as isize))
                                                                                                    .offset(i as isize))
                                                                                                    .offset(j as isize);
                                                                                                *fresh23 = malloc(
                                                                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                                        .wrapping_mul(tnoB as size_t),
                                                                                                ) as *mut ::core::ffi::c_double;
                                                                                                fread(
                                                                                                    (*(*(*(*(*(*(*COHP.offset(k1 as isize)).offset(k2 as isize))
                                                                                                        .offset(k3 as isize))
                                                                                                        .offset(spin as isize))
                                                                                                        .offset(p as isize))
                                                                                                        .offset(i as isize))
                                                                                                        .offset(j as isize))
                                                                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                                                                        as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                                    tnoB as size_t,
                                                                                                    fp_cohp,
                                                                                                );
                                                                                                fread(
                                                                                                    (*(*(*(*(*(*(*COOP.offset(k1 as isize)).offset(k2 as isize))
                                                                                                        .offset(k3 as isize))
                                                                                                        .offset(spin as isize))
                                                                                                        .offset(p as isize))
                                                                                                        .offset(i as isize))
                                                                                                        .offset(j as isize))
                                                                                                        .offset(0 as ::core::ffi::c_int as isize)
                                                                                                        as *mut ::core::ffi::c_double as *mut ::core::ffi::c_void,
                                                                                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                                                                                    tnoB as size_t,
                                                                                                    fp_cohp,
                                                                                                );
                                                                                                'port_c_scope_8978: {
                                                                                                    k = 0 as ::core::ffi::c_int;
                                                                                                    while k < tnoB {
                                                                                                        'port_c_scope_8982: {
                                                                                                            if show_flag != 0 {
                                                                                                                'port_c_scope_8985: {
                                                                                                                    printf(
                                                                                                                        b"spin=%2d p=%2d i=%2d j=%2d k=%2d COHP=%15.12f COOP=%15.12f\n\0"
                                                                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                                                                        spin,
                                                                                                                        p,
                                                                                                                        i,
                                                                                                                        j,
                                                                                                                        k,
                                                                                                                        *(*(*(*(*(*(*(*COHP.offset(k1 as isize))
                                                                                                                            .offset(k2 as isize))
                                                                                                                            .offset(k3 as isize))
                                                                                                                            .offset(spin as isize))
                                                                                                                            .offset(p as isize))
                                                                                                                            .offset(i as isize))
                                                                                                                            .offset(j as isize))
                                                                                                                            .offset(k as isize),
                                                                                                                        *(*(*(*(*(*(*(*COOP.offset(k1 as isize))
                                                                                                                            .offset(k2 as isize))
                                                                                                                            .offset(k3 as isize))
                                                                                                                            .offset(spin as isize))
                                                                                                                            .offset(p as isize))
                                                                                                                            .offset(i as isize))
                                                                                                                            .offset(j as isize))
                                                                                                                            .offset(k as isize),
                                                                                                                    );
                                                                                                                    fflush(CGlobals::stdout);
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
                                                                    p += 1;
                                                                }
                                                            }
                                                        }
                                                        spin += 1;
                                                    }
                                                }
                                            }
                                            k3 += 1;
                                        }
                                    }
                                }
                                k2 += 1;
                            }
                        }
                    }
                    k1 += 1;
                }
            }
        }
    }
    Delete_path_extension(file_cohp, &raw mut basename as *mut ::core::ffi::c_char);
    if Numk1 == 1 as ::core::ffi::c_int
        && Numk2 == 1 as ::core::ffi::c_int
        && Numk3 == 1 as ::core::ffi::c_int
    {
        'port_c_scope_8790: {
            printf(
                b"Kgrid= 1 1 1 => Gaussian Broadening is employed\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            method = 2 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_8791: {
            printf(
                b"Which method do you use?, Tetrahedron(1), Gaussian Broadening(2)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut method,
            );
            if method != 1 as ::core::ffi::c_int && method != 2 as ::core::ffi::c_int {
                'port_c_scope_8797: {
                    printf(
                        b"The method is not supported.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if method == 1 as ::core::ffi::c_int {
        'port_c_scope_8611: {
            tetrahedron(
                b"cohp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut basename as *mut ::core::ffi::c_char,
                SpinP_switch,
                ChemP,
                NumES,
                ko,
                COHP,
                COHP_num_pairs,
                GA_COHP,
                GB_COHP,
                tnoA_COHP,
                tnoB_COHP,
                l1_COHP,
                l2_COHP,
                l3_COHP,
                Numk1,
                Numk2,
                Numk3,
            );
            tetrahedron(
                b"coop\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut basename as *mut ::core::ffi::c_char,
                SpinP_switch,
                ChemP,
                NumES,
                ko,
                COOP,
                COHP_num_pairs,
                GA_COHP,
                GB_COHP,
                tnoA_COHP,
                tnoB_COHP,
                l1_COHP,
                l2_COHP,
                l3_COHP,
                Numk1,
                Numk2,
                Numk3,
            );
        }
    } else if method == 2 as ::core::ffi::c_int {
        'port_c_scope_8614: {
            gaussian_broadening(
                b"cohp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut basename as *mut ::core::ffi::c_char,
                SpinP_switch,
                ChemP,
                NumES,
                ko,
                COHP,
                COHP_num_pairs,
                GA_COHP,
                GB_COHP,
                tnoA_COHP,
                tnoB_COHP,
                l1_COHP,
                l2_COHP,
                l3_COHP,
                Numk1,
                Numk2,
                Numk3,
            );
            gaussian_broadening(
                b"coop\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
                &raw mut basename as *mut ::core::ffi::c_char,
                SpinP_switch,
                ChemP,
                NumES,
                ko,
                COOP,
                COHP_num_pairs,
                GA_COHP,
                GB_COHP,
                tnoA_COHP,
                tnoB_COHP,
                l1_COHP,
                l2_COHP,
                l3_COHP,
                Numk1,
                Numk2,
                Numk3,
            );
        }
    }
    'port_c_scope_7972: {
        k1 = 0 as ::core::ffi::c_int;
        while k1 < Numk1 {
            'port_c_scope_8192: {
                'port_c_scope_8193: {
                    k2 = 0 as ::core::ffi::c_int;
                    while k2 < Numk2 {
                        'port_c_scope_8219: {
                            'port_c_scope_8220: {
                                k3 = 0 as ::core::ffi::c_int;
                                while k3 < Numk3 {
                                    'port_c_scope_8254: {
                                        'port_c_scope_8255: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin <= SpinP_switch {
                                                'port_c_scope_8297: {
                                                    'port_c_scope_8298: {
                                                        p = 0 as ::core::ffi::c_int;
                                                        while p < NumES {
                                                            'port_c_scope_8348: {
                                                                'port_c_scope_8349: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < COHP_num_pairs {
                                                                        'port_c_scope_8408: {
                                                                            'port_c_scope_8409: {
                                                                                j = 0 as ::core::ffi::c_int;
                                                                                while j < *tnoA_COHP
                                                                                    .offset(
                                                                                        i as isize,
                                                                                    )
                                                                                {
                                                                                    'port_c_scope_8476: {
                                                                                        free(
                                                                                            *(*(*(*(*(*(*COHP.offset(k1 as isize)).offset(k2 as isize))
                                                                                                .offset(k3 as isize))
                                                                                                .offset(spin as isize))
                                                                                                .offset(p as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) as *mut ::core::ffi::c_void,
                                                                                        );
                                                                                        free(
                                                                                            *(*(*(*(*(*(*COOP.offset(k1 as isize)).offset(k2 as isize))
                                                                                                .offset(k3 as isize))
                                                                                                .offset(spin as isize))
                                                                                                .offset(p as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) as *mut ::core::ffi::c_void,
                                                                                        );
                                                                                    }
                                                                                    j += 1;
                                                                                }
                                                                            }
                                                                            free(
                                                                                *(*(*(*(*(*COHP.offset(k1 as isize)).offset(k2 as isize))
                                                                                    .offset(k3 as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                            free(
                                                                                *(*(*(*(*(*COOP.offset(k1 as isize)).offset(k2 as isize))
                                                                                    .offset(k3 as isize))
                                                                                    .offset(spin as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*(*(*COHP
                                                                        .offset(k1 as isize))
                                                                    .offset(k2 as isize))
                                                                    .offset(k3 as isize))
                                                                    .offset(spin as isize))
                                                                    .offset(p as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                                free(
                                                                    *(*(*(*(*COOP
                                                                        .offset(k1 as isize))
                                                                    .offset(k2 as isize))
                                                                    .offset(k3 as isize))
                                                                    .offset(spin as isize))
                                                                    .offset(p as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            p += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*(*(*COHP.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                    free(
                                                        *(*(*(*COOP.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                spin += 1;
                                            }
                                        }
                                        free(
                                            *(*(*COHP.offset(k1 as isize)).offset(k2 as isize))
                                                .offset(k3 as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                        free(
                                            *(*(*COOP.offset(k1 as isize)).offset(k2 as isize))
                                                .offset(k3 as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k3 += 1;
                                }
                            }
                            free(*(*COHP.offset(k1 as isize)).offset(k2 as isize)
                                as *mut ::core::ffi::c_void);
                            free(*(*COOP.offset(k1 as isize)).offset(k2 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        k2 += 1;
                    }
                }
                free(*COHP.offset(k1 as isize) as *mut ::core::ffi::c_void);
                free(*COOP.offset(k1 as isize) as *mut ::core::ffi::c_void);
            }
            k1 += 1;
        }
    }
    free(COHP as *mut ::core::ffi::c_void);
    free(COOP as *mut ::core::ffi::c_void);
    'port_c_scope_7975: {
        k1 = 0 as ::core::ffi::c_int;
        while k1 < Numk1 {
            'port_c_scope_8048: {
                'port_c_scope_8049: {
                    k2 = 0 as ::core::ffi::c_int;
                    while k2 < Numk2 {
                        'port_c_scope_8065: {
                            'port_c_scope_8066: {
                                k3 = 0 as ::core::ffi::c_int;
                                while k3 < Numk3 {
                                    'port_c_scope_8086: {
                                        'port_c_scope_8087: {
                                            spin = 0 as ::core::ffi::c_int;
                                            while spin < SpinP_switch + 1 as ::core::ffi::c_int {
                                                'port_c_scope_8111: {
                                                    free(
                                                        *(*(*(*ko.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                spin += 1;
                                            }
                                        }
                                        free(
                                            *(*(*ko.offset(k1 as isize)).offset(k2 as isize))
                                                .offset(k3 as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k3 += 1;
                                }
                            }
                            free(*(*ko.offset(k1 as isize)).offset(k2 as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        k2 += 1;
                    }
                }
                free(*ko.offset(k1 as isize) as *mut ::core::ffi::c_void);
            }
            k1 += 1;
        }
    }
    free(ko as *mut ::core::ffi::c_void);
    free(GA_COHP as *mut ::core::ffi::c_void);
    free(GB_COHP as *mut ::core::ffi::c_void);
    free(tnoA_COHP as *mut ::core::ffi::c_void);
    free(tnoB_COHP as *mut ::core::ffi::c_void);
    free(l1_COHP as *mut ::core::ffi::c_void);
    free(l2_COHP as *mut ::core::ffi::c_void);
    free(l3_COHP as *mut ::core::ffi::c_void);
    exit(0 as ::core::ffi::c_int);
}
pub unsafe extern "C" fn tetrahedron(
    mut mode: *mut ::core::ffi::c_char,
    mut basename: *mut ::core::ffi::c_char,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP: ::core::ffi::c_double,
    mut NumES: ::core::ffi::c_int,
    mut ko: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut COHP: *mut *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut COHP_num_pairs: ::core::ffi::c_int,
    mut GA_COHP: *mut ::core::ffi::c_int,
    mut GB_COHP: *mut ::core::ffi::c_int,
    mut tnoA_COHP: *mut ::core::ffi::c_int,
    mut tnoB_COHP: *mut ::core::ffi::c_int,
    mut l1_COHP: *mut ::core::ffi::c_int,
    mut l2_COHP: *mut ::core::ffi::c_int,
    mut l3_COHP: *mut ::core::ffi::c_int,
    mut Numk1: ::core::ffi::c_int,
    mut Numk2: ::core::ffi::c_int,
    mut Numk3: ::core::ffi::c_int,
) {
    let mut ie: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut i_in: ::core::ffi::c_int = 0;
    let mut j_in: ::core::ffi::c_int = 0;
    let mut k_in: ::core::ffi::c_int = 0;
    let mut ieg: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut iemin: ::core::ffi::c_int = 0;
    let mut iemax: ::core::ffi::c_int = 0;
    let mut ic: ::core::ffi::c_int = 0;
    let mut itetra: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut N_Dos: ::core::ffi::c_int = 0;
    let mut i_Dos: [::core::ffi::c_int; 10] = [0; 10];
    static mut Dos_N: ::core::ffi::c_int = 0;
    static mut pair_index: ::core::ffi::c_int = 0;
    let mut EnergyMesh: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TCOHP: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut COHP_ij: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut COHP_i: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut spindeg: ::core::ffi::c_double = 0.;
    let mut emin: ::core::ffi::c_double = 0.;
    let mut emax: ::core::ffi::c_double = 0.;
    let mut de: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut result: ::core::ffi::c_double = 0.;
    let mut nfac: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut buf: [::core::ffi::c_char; 2000] = [0; 2000];
    let mut buf2: [::core::ffi::c_char; 2000] = [0; 2000];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fext: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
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
    if SpinP_switch == 0 as ::core::ffi::c_int {
        spindeg = 2.0f64;
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        spindeg = 1.0f64;
    }
    if strcasecmp(mode, b"cohp\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        sprintf(
            &raw mut fext as *mut ::core::ffi::c_char,
            b"cohp\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if strcasecmp(mode, b"coop\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        sprintf(
            &raw mut fext as *mut ::core::ffi::c_char,
            b"coop\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if strcasecmp(mode, b"cohp\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_5918: {
            printf(
                b"Please input the number of energy meshes\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Dos_N,
            );
            if Dos_N < 1 as ::core::ffi::c_int {
                'port_c_scope_6004: {
                    printf(
                        b"The number of energy meshes should be a positive integer.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            printf(
                b"Which pair for COHP : (1 to %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                COHP_num_pairs,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut pair_index,
            );
            if pair_index < 1 as ::core::ffi::c_int || COHP_num_pairs < pair_index {
                'port_c_scope_5946: {
                    printf(
                        b"The index of COHP is not the range (1 to %d).\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        COHP_num_pairs,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            pair_index -= 1;
            if show_flag != 0 {
                printf(
                    b"pair_index=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    pair_index,
                );
            }
        }
    }
    GA_AN = *GA_COHP.offset(pair_index as isize);
    GB_AN = *GB_COHP.offset(pair_index as isize);
    tnoA = *tnoA_COHP.offset(pair_index as isize);
    tnoB = *tnoB_COHP.offset(pair_index as isize);
    l1 = *l1_COHP.offset(pair_index as isize);
    l2 = *l2_COHP.offset(pair_index as isize);
    l3 = *l3_COHP.offset(pair_index as isize);
    EnergyMesh = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    TCOHP = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_3480: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_5779: {
                let fresh0 = &raw mut *TCOHP.offset(spin as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Dos_N as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_5781: {
                    k = 0 as ::core::ffi::c_int;
                    while k < Dos_N {
                        *(*TCOHP.offset(spin as isize)).offset(k as isize) = 0.0f64;
                        k += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    COHP_ij = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3482: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_5632: {
                let fresh1 = &raw mut *COHP_ij.offset(spin as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(tnoA as size_t),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_5634: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_5638: {
                            let fresh2 =
                                &raw mut *(*COHP_ij.offset(spin as isize)).offset(i as isize);
                            *fresh2 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tnoB as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_5640: {
                                j = 0 as ::core::ffi::c_int;
                                while j < tnoB {
                                    'port_c_scope_5644: {
                                        let fresh3 = &raw mut *(*(*COHP_ij.offset(spin as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        *fresh3 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(Dos_N as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_5646: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < Dos_N {
                                                *(*(*(*COHP_ij.offset(spin as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize) = 0.0f64;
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
    COHP_i = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_3484: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_5524: {
                let fresh4 = &raw mut *COHP_i.offset(spin as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(tnoA as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_5526: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_5530: {
                            let fresh5 =
                                &raw mut *(*COHP_i.offset(spin as isize)).offset(i as isize);
                            *fresh5 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Dos_N as size_t),
                            ) as *mut ::core::ffi::c_double;
                            'port_c_scope_5532: {
                                k = 0 as ::core::ffi::c_int;
                                while k < Dos_N {
                                    *(*(*COHP_i.offset(spin as isize)).offset(i as isize))
                                        .offset(k as isize) = 0.0f64;
                                    k += 1;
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
    emin = 10000.0f64;
    emax = -10000.0f64;
    'port_c_scope_3487: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_5362: {
                'port_c_scope_5363: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < Numk1 {
                        'port_c_scope_5367: {
                            'port_c_scope_5368: {
                                k2 = 0 as ::core::ffi::c_int;
                                while k2 < Numk2 {
                                    'port_c_scope_5372: {
                                        'port_c_scope_5373: {
                                            k3 = 0 as ::core::ffi::c_int;
                                            while k3 < Numk3 {
                                                'port_c_scope_5377: {
                                                    if *(*(*(*(*ko.offset(k1 as isize))
                                                        .offset(k2 as isize))
                                                    .offset(k3 as isize))
                                                    .offset(spin as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        < emin
                                                    {
                                                        emin = *(*(*(*(*ko.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize);
                                                    }
                                                    if emax
                                                        < *(*(*(*(*ko.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize))
                                                        .offset(
                                                            (NumES - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        )
                                                    {
                                                        emax = *(*(*(*(*ko.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize))
                                                        .offset(
                                                            (NumES - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                    }
                                                }
                                                k3 += 1;
                                            }
                                        }
                                    }
                                    k2 += 1;
                                }
                            }
                        }
                        k1 += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    emin -= 0.2f64;
    emax += 0.2f64;
    de = (emax - emin) / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    'port_c_scope_3491: {
        ie = 0 as ::core::ffi::c_int;
        while ie < Dos_N {
            *EnergyMesh.offset(ie as isize) = emin + de * ie as ::core::ffi::c_double;
            ie += 1;
        }
    }
    'port_c_scope_3492: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_4814: {
                'port_c_scope_4815: {
                    ieg = 0 as ::core::ffi::c_int;
                    while ieg < NumES {
                        'port_c_scope_4819: {
                            'port_c_scope_4820: {
                                k1 = 0 as ::core::ffi::c_int;
                                while k1 < Numk1 {
                                    'port_c_scope_4824: {
                                        'port_c_scope_4825: {
                                            k2 = 0 as ::core::ffi::c_int;
                                            while k2 < Numk2 {
                                                'port_c_scope_4829: {
                                                    'port_c_scope_4830: {
                                                        k3 = 0 as ::core::ffi::c_int;
                                                        while k3 < Numk3 {
                                                            'port_c_scope_4834: {
                                                                'port_c_scope_4835: {
                                                                    i_in = 0 as ::core::ffi::c_int;
                                                                    while i_in
                                                                        < 2 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_5176: {
                                                                            'port_c_scope_5177: {
                                                                                j_in = 0 as ::core::ffi::c_int;
                                                                                while j_in < 2 as ::core::ffi::c_int {
                                                                                    'port_c_scope_5181: {
                                                                                        'port_c_scope_5182: {
                                                                                            k_in = 0 as ::core::ffi::c_int;
                                                                                            while k_in < 2 as ::core::ffi::c_int {
                                                                                                'port_c_scope_5186: {
                                                                                                    cell_e[(i_in * 4 as ::core::ffi::c_int
                                                                                                        + j_in * 2 as ::core::ffi::c_int + k_in) as usize] = *(*(*(*(*ko
                                                                                                        .offset(((k1 + i_in) % Numk1) as isize))
                                                                                                        .offset(((k2 + j_in) % Numk2) as isize))
                                                                                                        .offset(((k3 + k_in) % Numk3) as isize))
                                                                                                        .offset(spin as isize))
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
                                                                'port_c_scope_4836: {
                                                                    itetra =
                                                                        0 as ::core::ffi::c_int;
                                                                    while itetra
                                                                        < 6 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_4840: {
                                                                            'port_c_scope_4841: {
                                                                                ic = 0 as ::core::ffi::c_int;
                                                                                while ic < 4 as ::core::ffi::c_int {
                                                                                    'port_c_scope_5091: {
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
                                                                            x = (tetra_e[0 as ::core::ffi::c_int as usize] - emin)
                                                                                / (emax - emin)
                                                                                * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                                - 1.0f64;
                                                                            iemin = x as ::core::ffi::c_int;
                                                                            x = (tetra_e[3 as ::core::ffi::c_int as usize] - emin)
                                                                                / (emax - emin)
                                                                                * (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                                                                + 1.0f64;
                                                                            iemax = x as ::core::ffi::c_int;
                                                                            if iemin < 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_5006: {
                                                                                    iemin = 0 as ::core::ffi::c_int;
                                                                                }
                                                                            }
                                                                            if iemax >= Dos_N {
                                                                                'port_c_scope_4993: {
                                                                                    iemax = Dos_N - 1 as ::core::ffi::c_int;
                                                                                }
                                                                            }
                                                                            if 0 as ::core::ffi::c_int <= iemin && iemin < Dos_N
                                                                                && 0 as ::core::ffi::c_int <= iemax && iemax < Dos_N
                                                                            {
                                                                                'port_c_scope_4851: {
                                                                                    'port_c_scope_4852: {
                                                                                        ie = iemin;
                                                                                        while ie <= iemax {
                                                                                            'port_c_scope_4856: {
                                                                                                ATM_Dos(
                                                                                                    &raw mut tetra_e as *mut ::core::ffi::c_double,
                                                                                                    EnergyMesh.offset(ie as isize)
                                                                                                        as *mut ::core::ffi::c_double,
                                                                                                    &raw mut result,
                                                                                                );
                                                                                                'port_c_scope_4858: {
                                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                                    while i < tnoA {
                                                                                                        'port_c_scope_4862: {
                                                                                                            'port_c_scope_4863: {
                                                                                                                j = 0 as ::core::ffi::c_int;
                                                                                                                while j < tnoB {
                                                                                                                    'port_c_scope_4867: {
                                                                                                                        *(*(*(*COHP_ij.offset(spin as isize)).offset(i as isize))
                                                                                                                            .offset(j as isize))
                                                                                                                            .offset(ie as isize)
                                                                                                                            += result
                                                                                                                                * *(*(*(*(*(*(*(*COHP.offset(k1 as isize))
                                                                                                                                    .offset(k2 as isize))
                                                                                                                                    .offset(k3 as isize))
                                                                                                                                    .offset(spin as isize))
                                                                                                                                    .offset(ieg as isize))
                                                                                                                                    .offset(pair_index as isize))
                                                                                                                                    .offset(i as isize))
                                                                                                                                    .offset(j as isize);
                                                                                                                    }
                                                                                                                    j += 1;
                                                                                                                }
                                                                                                            }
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
                                                                        itetra += 1;
                                                                    }
                                                                }
                                                            }
                                                            k3 += 1;
                                                        }
                                                    }
                                                }
                                                k2 += 1;
                                            }
                                        }
                                    }
                                    k1 += 1;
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
    printf(b"generating...\n\0" as *const u8 as *const ::core::ffi::c_char);
    nfac = 1.0f64 / (Numk1 * Numk2 * Numk3 * 6 as ::core::ffi::c_int) as ::core::ffi::c_double;
    'port_c_scope_3495: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_4419: {
                'port_c_scope_4420: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_4424: {
                            'port_c_scope_4425: {
                                j = 0 as ::core::ffi::c_int;
                                while j < tnoB {
                                    'port_c_scope_4429: {
                                        'port_c_scope_4430: {
                                            ie = 0 as ::core::ffi::c_int;
                                            while ie < Dos_N {
                                                'port_c_scope_4715: {
                                                    *(*(*(*COHP_ij.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(ie as isize) = *(*(*(*COHP_ij
                                                        .offset(spin as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(ie as isize)
                                                        * nfac;
                                                }
                                                ie += 1;
                                            }
                                        }
                                        sprintf(
                                            &raw mut file1 as *mut ::core::ffi::c_char,
                                            b"%s_i%i_o%i_o%i_s%i_tetra.%s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            basename,
                                            pair_index + 1 as ::core::ffi::c_int,
                                            i,
                                            j,
                                            spin,
                                            &raw mut fext as *mut ::core::ffi::c_char,
                                        );
                                        fp = fopen(
                                            &raw mut file1 as *mut ::core::ffi::c_char,
                                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                        ) as *mut FILE;
                                        if !fp.is_null() {
                                            'port_c_scope_4434: {
                                                sum0 = 0.0f64;
                                                'port_c_scope_4445: {
                                                    ie = 0 as ::core::ffi::c_int;
                                                    while ie < Dos_N {
                                                        'port_c_scope_4629: {
                                                            if *EnergyMesh.offset(ie as isize)
                                                                <= ChemP
                                                            {
                                                                sum0 += *(*(*(*COHP_ij
                                                                    .offset(spin as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(ie as isize)
                                                                    * de;
                                                            }
                                                        }
                                                        ie += 1;
                                                    }
                                                }
                                                if strcasecmp(
                                                    mode,
                                                    b"cohp\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                ) == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_4559: {
                                                        fprintf(
                                                            fp,
                                                            b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial Band Energy=%18.15f (Hartree), %18.15f (eV)\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            ChemP,
                                                            ChemP * eV2Hartree,
                                                            sum0 * spindeg,
                                                            sum0 * eV2Hartree * spindeg,
                                                        );
                                                    }
                                                } else if strcasecmp(
                                                    mode,
                                                    b"coop\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                ) == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_4562: {
                                                        fprintf(
                                                            fp,
                                                            b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial occupation=%18.15f\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            ChemP,
                                                            ChemP * eV2Hartree,
                                                            sum0 * spindeg,
                                                        );
                                                    }
                                                }
                                                fprintf(
                                                    fp,
                                                    b"# energy(eV), COHP (dimensionless), integral of COHP\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                                sum = 0.0f64;
                                                'port_c_scope_4449: {
                                                    ie = 0 as ::core::ffi::c_int;
                                                    while ie < Dos_N {
                                                        'port_c_scope_4467: {
                                                            sum += *(*(*(*COHP_ij
                                                                .offset(spin as isize))
                                                            .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(ie as isize)
                                                                * de;
                                                            fprintf(
                                                                fp,
                                                                b"%18.15f %18.15f %18.15f\n\0"
                                                                    as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                (*EnergyMesh.offset(ie as isize)
                                                                    - ChemP)
                                                                    * eV2Hartree,
                                                                *(*(*(*COHP_ij
                                                                    .offset(spin as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(ie as isize)
                                                                    * spindeg,
                                                                sum * eV2Hartree * spindeg,
                                                            );
                                                        }
                                                        ie += 1;
                                                    }
                                                }
                                                printf(
                                                    b" %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                );
                                                fclose(fp);
                                            }
                                        } else {
                                            'port_c_scope_4435: {
                                                printf(
                                                    b"Failure of saving %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                );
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
    'port_c_scope_3496: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_4059: {
                'port_c_scope_4060: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_4064: {
                            'port_c_scope_4065: {
                                ie = 0 as ::core::ffi::c_int;
                                while ie < Dos_N {
                                    'port_c_scope_4336: {
                                        sum = 0.0f64;
                                        'port_c_scope_4338: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tnoB {
                                                'port_c_scope_4359: {
                                                    sum += *(*(*(*COHP_ij.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(ie as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                        *(*(*COHP_i.offset(spin as isize)).offset(i as isize))
                                            .offset(ie as isize) = sum;
                                    }
                                    ie += 1;
                                }
                            }
                            sprintf(
                                &raw mut file1 as *mut ::core::ffi::c_char,
                                b"%s_i%i_o%i_s%i_tetra.%s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                basename,
                                pair_index + 1 as ::core::ffi::c_int,
                                i,
                                spin,
                                &raw mut fext as *mut ::core::ffi::c_char,
                            );
                            fp = fopen(
                                &raw mut file1 as *mut ::core::ffi::c_char,
                                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut FILE;
                            if !fp.is_null() {
                                'port_c_scope_4069: {
                                    sum0 = 0.0f64;
                                    'port_c_scope_4080: {
                                        ie = 0 as ::core::ffi::c_int;
                                        while ie < Dos_N {
                                            'port_c_scope_4256: {
                                                if *EnergyMesh.offset(ie as isize) <= ChemP {
                                                    sum0 += *(*(*COHP_i.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .offset(ie as isize)
                                                        * de;
                                                }
                                            }
                                            ie += 1;
                                        }
                                    }
                                    if strcasecmp(
                                        mode,
                                        b"cohp\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_4186: {
                                            fprintf(
                                                fp,
                                                b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial Band Energy=%18.15f (Hartree), %18.15f (eV)\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                ChemP,
                                                ChemP * eV2Hartree,
                                                sum0 * spindeg,
                                                sum0 * eV2Hartree * spindeg,
                                            );
                                        }
                                    } else if strcasecmp(
                                        mode,
                                        b"coop\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_4189: {
                                            fprintf(
                                                fp,
                                                b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial occupation=%18.15f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                ChemP,
                                                ChemP * eV2Hartree,
                                                sum0 * spindeg,
                                            );
                                        }
                                    }
                                    fprintf(
                                        fp,
                                        b"# energy(eV), COHP (dimensionless), integral of COHP\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    sum = 0.0f64;
                                    'port_c_scope_4084: {
                                        ie = 0 as ::core::ffi::c_int;
                                        while ie < Dos_N {
                                            'port_c_scope_4102: {
                                                sum += *(*(*COHP_i.offset(spin as isize))
                                                    .offset(i as isize))
                                                .offset(ie as isize)
                                                    * de;
                                                fprintf(
                                                    fp,
                                                    b"%18.15f %18.15f %18.15f\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*EnergyMesh.offset(ie as isize) - ChemP)
                                                        * eV2Hartree,
                                                    *(*(*COHP_i.offset(spin as isize))
                                                        .offset(i as isize))
                                                    .offset(ie as isize)
                                                        * spindeg,
                                                    sum * eV2Hartree * spindeg,
                                                );
                                            }
                                            ie += 1;
                                        }
                                    }
                                    printf(
                                        b" %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                    );
                                    fclose(fp);
                                }
                            } else {
                                'port_c_scope_4070: {
                                    printf(
                                        b"Failure of saving %s\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                    );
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
    'port_c_scope_3497: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_3708: {
                'port_c_scope_3709: {
                    ie = 0 as ::core::ffi::c_int;
                    while ie < Dos_N {
                        'port_c_scope_3992: {
                            sum = 0.0f64;
                            'port_c_scope_3994: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tnoA {
                                    'port_c_scope_4011: {
                                        sum += *(*(*COHP_i.offset(spin as isize))
                                            .offset(i as isize))
                                        .offset(ie as isize);
                                    }
                                    i += 1;
                                }
                            }
                            *(*TCOHP.offset(spin as isize)).offset(ie as isize) = sum;
                        }
                        ie += 1;
                    }
                }
                sprintf(
                    &raw mut file1 as *mut ::core::ffi::c_char,
                    b"%s_i%i_s%i_tetra.%s\0" as *const u8 as *const ::core::ffi::c_char,
                    basename,
                    pair_index + 1 as ::core::ffi::c_int,
                    spin,
                    &raw mut fext as *mut ::core::ffi::c_char,
                );
                fp = fopen(
                    &raw mut file1 as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_3713: {
                        sum0 = 0.0f64;
                        'port_c_scope_3728: {
                            ie = 0 as ::core::ffi::c_int;
                            while ie < Dos_N {
                                'port_c_scope_3912: {
                                    if *EnergyMesh.offset(ie as isize) <= ChemP {
                                        sum0 += *(*TCOHP.offset(spin as isize)).offset(ie as isize)
                                            * de;
                                    }
                                }
                                ie += 1;
                            }
                        }
                        if strcasecmp(mode, b"cohp\0" as *const u8 as *const ::core::ffi::c_char)
                            == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_3838: {
                                fprintf(
                                    fp,
                                    b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial Band Energy=%18.15f (Hartree), %18.15f (eV)\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    ChemP,
                                    ChemP * eV2Hartree,
                                    sum0 * spindeg,
                                    sum0 * eV2Hartree * spindeg,
                                );
                            }
                        } else if strcasecmp(
                            mode,
                            b"coop\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_3841: {
                                fprintf(
                                    fp,
                                    b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial occupation=%18.15f\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    ChemP,
                                    ChemP * eV2Hartree,
                                    sum0 * spindeg,
                                );
                            }
                        }
                        fprintf(
                            fp,
                            b"# energy(eV), COHP (dimensionless), integral of COHP\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        sum = 0.0f64;
                        'port_c_scope_3732: {
                            ie = 0 as ::core::ffi::c_int;
                            while ie < Dos_N {
                                'port_c_scope_3753: {
                                    sum += *(*TCOHP.offset(spin as isize)).offset(ie as isize) * de;
                                    fprintf(
                                        fp,
                                        b"%18.15f %18.15f %18.15f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*EnergyMesh.offset(ie as isize) - ChemP) * eV2Hartree,
                                        *(*TCOHP.offset(spin as isize)).offset(ie as isize)
                                            * spindeg,
                                        sum * eV2Hartree * spindeg,
                                    );
                                }
                                ie += 1;
                            }
                        }
                        printf(
                            b" %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file1 as *mut ::core::ffi::c_char,
                        );
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_3714: {
                        printf(
                            b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file1 as *mut ::core::ffi::c_char,
                        );
                    }
                }
            }
            spin += 1;
        }
    }
    free(EnergyMesh as *mut ::core::ffi::c_void);
    'port_c_scope_3499: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_3675: {
                free(*TCOHP.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(TCOHP as *mut ::core::ffi::c_void);
    'port_c_scope_3501: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_3580: {
                'port_c_scope_3581: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_3596: {
                            'port_c_scope_3597: {
                                j = 0 as ::core::ffi::c_int;
                                while j < tnoB {
                                    'port_c_scope_3616: {
                                        free(
                                            *(*(*COHP_ij.offset(spin as isize)).offset(i as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*(*COHP_ij.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*COHP_ij.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(COHP_ij as *mut ::core::ffi::c_void);
    'port_c_scope_3503: {
        spin = 0 as ::core::ffi::c_int;
        while spin < SpinP_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_3516: {
                'port_c_scope_3517: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_3533: {
                            free(*(*COHP_i.offset(spin as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*COHP_i.offset(spin as isize) as *mut ::core::ffi::c_void);
            }
            spin += 1;
        }
    }
    free(COHP_i as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn gaussian_broadening(
    mut mode: *mut ::core::ffi::c_char,
    mut basename: *mut ::core::ffi::c_char,
    mut SpinP_switch: ::core::ffi::c_int,
    mut ChemP: ::core::ffi::c_double,
    mut NumES: ::core::ffi::c_int,
    mut ko: *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut COHP: *mut *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
    mut COHP_num_pairs: ::core::ffi::c_int,
    mut GA_COHP: *mut ::core::ffi::c_int,
    mut GB_COHP: *mut ::core::ffi::c_int,
    mut tnoA_COHP: *mut ::core::ffi::c_int,
    mut tnoB_COHP: *mut ::core::ffi::c_int,
    mut l1_COHP: *mut ::core::ffi::c_int,
    mut l2_COHP: *mut ::core::ffi::c_int,
    mut l3_COHP: *mut ::core::ffi::c_int,
    mut Numk1: ::core::ffi::c_int,
    mut Numk2: ::core::ffi::c_int,
    mut Numk3: ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut k1: ::core::ffi::c_int = 0;
    let mut k2: ::core::ffi::c_int = 0;
    let mut k3: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut l1: ::core::ffi::c_int = 0;
    let mut l2: ::core::ffi::c_int = 0;
    let mut l3: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut e: ::core::ffi::c_double = 0.;
    let mut de: ::core::ffi::c_double = 0.;
    let mut spindeg: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut coe: ::core::ffi::c_double = 0.;
    let mut e0: ::core::ffi::c_double = 0.;
    let mut emin: ::core::ffi::c_double = 0.;
    let mut emax: ::core::ffi::c_double = 0.;
    static mut Dos_N: ::core::ffi::c_int = 0;
    static mut pair_index: ::core::ffi::c_int = 0;
    static mut gaussian: ::core::ffi::c_double = 0.;
    static mut nfac: ::core::ffi::c_double = 0.;
    let mut buf: [::core::ffi::c_char; 2000] = [0; 2000];
    let mut buf2: [::core::ffi::c_char; 2000] = [0; 2000];
    let mut tweight: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut pweight: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut weight: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut file1: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    let mut fext: [::core::ffi::c_char; YOUSO10 as usize] = [0; YOUSO10 as usize];
    if SpinP_switch == 0 as ::core::ffi::c_int {
        spindeg = 2.0f64;
    } else if SpinP_switch == 1 as ::core::ffi::c_int {
        spindeg = 1.0f64;
    }
    if strcasecmp(mode, b"cohp\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        sprintf(
            &raw mut fext as *mut ::core::ffi::c_char,
            b"cohp\0" as *const u8 as *const ::core::ffi::c_char,
        );
    } else if strcasecmp(mode, b"coop\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        sprintf(
            &raw mut fext as *mut ::core::ffi::c_char,
            b"coop\0" as *const u8 as *const ::core::ffi::c_char,
        );
    }
    if strcasecmp(mode, b"cohp\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_7575: {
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
                &raw mut gaussian,
            );
            gaussian = gaussian / eV2Hartree;
            nfac =
                1.0f64 / (gaussian * sqrt(PI) * (Numk1 * Numk2 * Numk3) as ::core::ffi::c_double);
            if gaussian < 0.0f64 {
                'port_c_scope_7695: {
                    printf(
                        b"The width of gaussian should be positive.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            printf(
                b"Please input the number of energy meshes\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Dos_N,
            );
            if Dos_N < 1 as ::core::ffi::c_int {
                'port_c_scope_7656: {
                    printf(
                        b"The number of energy meshes should be a positive integer.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            printf(
                b"Which pair for COHP : (1 to %d)\n\0" as *const u8 as *const ::core::ffi::c_char,
                COHP_num_pairs,
            );
            fgets(
                &raw mut buf as *mut ::core::ffi::c_char,
                1000 as ::core::ffi::c_int,
                CGlobals::stdin,
            );
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut pair_index,
            );
            if pair_index < 1 as ::core::ffi::c_int || COHP_num_pairs < pair_index {
                'port_c_scope_7606: {
                    printf(
                        b"The index of COHP is not the range (1 to %d).\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        COHP_num_pairs,
                    );
                    exit(0 as ::core::ffi::c_int);
                }
            }
            pair_index -= 1;
            if show_flag != 0 {
                printf(
                    b"pair_index=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                    pair_index,
                );
            }
        }
    }
    tweight = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    pweight = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    weight = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Dos_N as size_t),
    ) as *mut ::core::ffi::c_double;
    GA_AN = *GA_COHP.offset(pair_index as isize);
    GB_AN = *GB_COHP.offset(pair_index as isize);
    tnoA = *tnoA_COHP.offset(pair_index as isize);
    tnoB = *tnoB_COHP.offset(pair_index as isize);
    l1 = *l1_COHP.offset(pair_index as isize);
    l2 = *l2_COHP.offset(pair_index as isize);
    l3 = *l3_COHP.offset(pair_index as isize);
    printf(b"generating...\n\0" as *const u8 as *const ::core::ffi::c_char);
    emin = 10000.0f64;
    emax = -10000.0f64;
    'port_c_scope_6158: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_7316: {
                'port_c_scope_7317: {
                    k1 = 0 as ::core::ffi::c_int;
                    while k1 < Numk1 {
                        'port_c_scope_7321: {
                            'port_c_scope_7322: {
                                k2 = 0 as ::core::ffi::c_int;
                                while k2 < Numk2 {
                                    'port_c_scope_7326: {
                                        'port_c_scope_7327: {
                                            k3 = 0 as ::core::ffi::c_int;
                                            while k3 < Numk3 {
                                                'port_c_scope_7331: {
                                                    if *(*(*(*(*ko.offset(k1 as isize))
                                                        .offset(k2 as isize))
                                                    .offset(k3 as isize))
                                                    .offset(spin as isize))
                                                    .offset(0 as ::core::ffi::c_int as isize)
                                                        < emin
                                                    {
                                                        emin = *(*(*(*(*ko.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize))
                                                        .offset(0 as ::core::ffi::c_int as isize);
                                                    }
                                                    if emax
                                                        < *(*(*(*(*ko.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize))
                                                        .offset(
                                                            (NumES - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        )
                                                    {
                                                        emax = *(*(*(*(*ko.offset(k1 as isize))
                                                            .offset(k2 as isize))
                                                        .offset(k3 as isize))
                                                        .offset(spin as isize))
                                                        .offset(
                                                            (NumES - 1 as ::core::ffi::c_int)
                                                                as isize,
                                                        );
                                                    }
                                                }
                                                k3 += 1;
                                            }
                                        }
                                    }
                                    k2 += 1;
                                }
                            }
                        }
                        k1 += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    emin -= 10.0f64 * gaussian;
    emax += 10.0f64 * gaussian;
    de = (emax - emin) / (Dos_N - 1 as ::core::ffi::c_int) as ::core::ffi::c_double;
    'port_c_scope_6162: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= SpinP_switch {
            'port_c_scope_6190: {
                'port_c_scope_6191: {
                    m = 0 as ::core::ffi::c_int;
                    while m < Dos_N {
                        *tweight.offset(m as isize) = 0.0f64;
                        m += 1;
                    }
                }
                'port_c_scope_6192: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tnoA {
                        'port_c_scope_6466: {
                            'port_c_scope_6467: {
                                m = 0 as ::core::ffi::c_int;
                                while m < Dos_N {
                                    *pweight.offset(m as isize) = 0.0f64;
                                    m += 1;
                                }
                            }
                            'port_c_scope_6468: {
                                j = 0 as ::core::ffi::c_int;
                                while j < tnoB {
                                    'port_c_scope_6731: {
                                        'port_c_scope_6732: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < Dos_N {
                                                *weight.offset(m as isize) = 0.0f64;
                                                m += 1;
                                            }
                                        }
                                        'port_c_scope_6733: {
                                            k1 = 0 as ::core::ffi::c_int;
                                            while k1 < Numk1 {
                                                'port_c_scope_6998: {
                                                    'port_c_scope_6999: {
                                                        k2 = 0 as ::core::ffi::c_int;
                                                        while k2 < Numk2 {
                                                            'port_c_scope_7003: {
                                                                'port_c_scope_7004: {
                                                                    k3 = 0 as ::core::ffi::c_int;
                                                                    while k3 < Numk3 {
                                                                        'port_c_scope_7008: {
                                                                            'port_c_scope_7009: {
                                                                                p = 0 as ::core::ffi::c_int;
                                                                                while p < NumES {
                                                                                    'port_c_scope_7013: {
                                                                                        e0 = *(*(*(*(*ko.offset(k1 as isize)).offset(k2 as isize))
                                                                                            .offset(k3 as isize))
                                                                                            .offset(spin as isize))
                                                                                            .offset(p as isize);
                                                                                        coe = *(*(*(*(*(*(*(*COHP.offset(k1 as isize))
                                                                                            .offset(k2 as isize))
                                                                                            .offset(k3 as isize))
                                                                                            .offset(spin as isize))
                                                                                            .offset(p as isize))
                                                                                            .offset(pair_index as isize))
                                                                                            .offset(i as isize))
                                                                                            .offset(j as isize);
                                                                                        'port_c_scope_7016: {
                                                                                            k = 0 as ::core::ffi::c_int;
                                                                                            while k < Dos_N {
                                                                                                'port_c_scope_7020: {
                                                                                                    e = emin + de * k as ::core::ffi::c_double;
                                                                                                    d = (e - e0) / gaussian;
                                                                                                    tmp = coe * exp(-d * d) * nfac;
                                                                                                    *weight.offset(k as isize) += tmp;
                                                                                                    *pweight.offset(k as isize) += tmp;
                                                                                                    *tweight.offset(k as isize) += tmp;
                                                                                                }
                                                                                                k += 1;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    p += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        k3 += 1;
                                                                    }
                                                                }
                                                            }
                                                            k2 += 1;
                                                        }
                                                    }
                                                }
                                                k1 += 1;
                                            }
                                        }
                                        sprintf(
                                            &raw mut file1 as *mut ::core::ffi::c_char,
                                            b"%s_i%i_o%i_o%i_s%i_gauss.%s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            basename,
                                            pair_index + 1 as ::core::ffi::c_int,
                                            i,
                                            j,
                                            spin,
                                            &raw mut fext as *mut ::core::ffi::c_char,
                                        );
                                        fp = fopen(
                                            &raw mut file1 as *mut ::core::ffi::c_char,
                                            b"w\0" as *const u8 as *const ::core::ffi::c_char,
                                        ) as *mut FILE;
                                        if !fp.is_null() {
                                            'port_c_scope_6737: {
                                                sum0 = 0.0f64;
                                                'port_c_scope_6748: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < Dos_N {
                                                        'port_c_scope_6916: {
                                                            e = emin
                                                                + de * k as ::core::ffi::c_double;
                                                            if e <= ChemP {
                                                                sum0 +=
                                                                    *weight.offset(k as isize) * de;
                                                            }
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                                if strcasecmp(
                                                    mode,
                                                    b"cohp\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                ) == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_6846: {
                                                        fprintf(
                                                            fp,
                                                            b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial Band Energy=%18.15f (Hartree), %18.15f (eV)\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            ChemP,
                                                            ChemP * eV2Hartree,
                                                            sum0 * spindeg,
                                                            sum0 * eV2Hartree * spindeg,
                                                        );
                                                    }
                                                } else if strcasecmp(
                                                    mode,
                                                    b"coop\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                ) == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_6849: {
                                                        fprintf(
                                                            fp,
                                                            b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial occupation=%18.15f\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            ChemP,
                                                            ChemP * eV2Hartree,
                                                            sum0 * spindeg,
                                                        );
                                                    }
                                                }
                                                fprintf(
                                                    fp,
                                                    b"# energy(eV), COOP (states/eV), integral of COOP\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                                sum = 0.0f64;
                                                'port_c_scope_6752: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < Dos_N {
                                                        'port_c_scope_6770: {
                                                            e = emin
                                                                + de * k as ::core::ffi::c_double;
                                                            sum += *weight.offset(k as isize) * de;
                                                            fprintf(
                                                                fp,
                                                                b"%18.15f %18.15f %18.15f\n\0"
                                                                    as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                (e - ChemP) * eV2Hartree,
                                                                *weight.offset(k as isize)
                                                                    * spindeg,
                                                                sum * eV2Hartree * spindeg,
                                                            );
                                                        }
                                                        k += 1;
                                                    }
                                                }
                                                printf(
                                                    b" %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                );
                                                fclose(fp);
                                            }
                                        } else {
                                            'port_c_scope_6738: {
                                                printf(
                                                    b"Failure of saving %s\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut file1 as *mut ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                    }
                                    j += 1;
                                }
                            }
                            sprintf(
                                &raw mut file1 as *mut ::core::ffi::c_char,
                                b"%s_i%i_o%i_s%i_gauss.%s\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                basename,
                                pair_index + 1 as ::core::ffi::c_int,
                                i,
                                spin,
                                &raw mut fext as *mut ::core::ffi::c_char,
                            );
                            fp = fopen(
                                &raw mut file1 as *mut ::core::ffi::c_char,
                                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                            ) as *mut FILE;
                            if !fp.is_null() {
                                'port_c_scope_6472: {
                                    sum0 = 0.0f64;
                                    'port_c_scope_6483: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Dos_N {
                                            'port_c_scope_6651: {
                                                e = emin + de * k as ::core::ffi::c_double;
                                                if e <= ChemP {
                                                    sum0 += *pweight.offset(k as isize) * de;
                                                }
                                            }
                                            k += 1;
                                        }
                                    }
                                    if strcasecmp(
                                        mode,
                                        b"cohp\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_6581: {
                                            fprintf(
                                                fp,
                                                b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial Band Energy=%18.15f (Hartree), %18.15f (eV)\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                ChemP,
                                                ChemP * eV2Hartree,
                                                sum0 * spindeg,
                                                sum0 * eV2Hartree * spindeg,
                                            );
                                        }
                                    } else if strcasecmp(
                                        mode,
                                        b"coop\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_6584: {
                                            fprintf(
                                                fp,
                                                b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial occupation=%18.15f\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                ChemP,
                                                ChemP * eV2Hartree,
                                                sum0 * spindeg,
                                            );
                                        }
                                    }
                                    fprintf(
                                        fp,
                                        b"# energy(eV), COOP (states/eV), integral of COOP\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    sum = 0.0f64;
                                    'port_c_scope_6487: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < Dos_N {
                                            'port_c_scope_6505: {
                                                e = emin + de * k as ::core::ffi::c_double;
                                                sum += *pweight.offset(k as isize) * de;
                                                fprintf(
                                                    fp,
                                                    b"%18.15f %18.15f %18.15f\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (e - ChemP) * eV2Hartree,
                                                    *pweight.offset(k as isize) * spindeg,
                                                    sum * eV2Hartree * spindeg,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    fclose(fp);
                                    printf(
                                        b" %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                    );
                                }
                            } else {
                                'port_c_scope_6473: {
                                    printf(
                                        b"Failure of saving %s\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut file1 as *mut ::core::ffi::c_char,
                                    );
                                }
                            }
                        }
                        i += 1;
                    }
                }
                sprintf(
                    &raw mut file1 as *mut ::core::ffi::c_char,
                    b"%s_i%i_s%i_gauss.%s\0" as *const u8 as *const ::core::ffi::c_char,
                    basename,
                    pair_index + 1 as ::core::ffi::c_int,
                    spin,
                    &raw mut fext as *mut ::core::ffi::c_char,
                );
                fp = fopen(
                    &raw mut file1 as *mut ::core::ffi::c_char,
                    b"w\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_6196: {
                        sum0 = 0.0f64;
                        'port_c_scope_6208: {
                            k = 0 as ::core::ffi::c_int;
                            while k < Dos_N {
                                'port_c_scope_6386: {
                                    e = emin + de * k as ::core::ffi::c_double;
                                    if e <= ChemP {
                                        sum0 += *tweight.offset(k as isize) * de;
                                    }
                                }
                                k += 1;
                            }
                        }
                        if strcasecmp(mode, b"cohp\0" as *const u8 as *const ::core::ffi::c_char)
                            == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_6315: {
                                fprintf(
                                    fp,
                                    b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial Band Energy=%18.15f (Hartree), %18.15f (eV)\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    ChemP,
                                    ChemP * eV2Hartree,
                                    sum0 * spindeg,
                                    sum0 * eV2Hartree * spindeg,
                                );
                            }
                        } else if strcasecmp(
                            mode,
                            b"coop\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_6318: {
                                fprintf(
                                    fp,
                                    b"# ChemP=%18.15f (Hartree), %18.15f (eV), Partial occupation=%18.15f\n\0"
                                        as *const u8 as *const ::core::ffi::c_char,
                                    ChemP,
                                    ChemP * eV2Hartree,
                                    sum0 * spindeg,
                                );
                            }
                        }
                        fprintf(
                            fp,
                            b"# energy(eV), COOP (states/eV), integral of COOP\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        sum = 0.0f64;
                        'port_c_scope_6212: {
                            k = 0 as ::core::ffi::c_int;
                            while k < Dos_N {
                                'port_c_scope_6231: {
                                    e = emin + de * k as ::core::ffi::c_double;
                                    sum += *tweight.offset(k as isize) * de;
                                    fprintf(
                                        fp,
                                        b"%18.15f %18.15f %18.15f\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (e - ChemP) * eV2Hartree,
                                        *tweight.offset(k as isize) * spindeg,
                                        sum * eV2Hartree * spindeg,
                                    );
                                }
                                k += 1;
                            }
                        }
                        fclose(fp);
                        printf(
                            b" %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file1 as *mut ::core::ffi::c_char,
                        );
                    }
                } else {
                    'port_c_scope_6197: {
                        printf(
                            b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut file1 as *mut ::core::ffi::c_char,
                        );
                    }
                }
            }
            spin += 1;
        }
    }
    free(tweight as *mut ::core::ffi::c_void);
    free(pweight as *mut ::core::ffi::c_void);
    free(weight as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Delete_path_extension(
    mut s0: *mut ::core::ffi::c_char,
    mut r0: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    c = rindex(s0, '/' as i32);
    if !c.is_null() {
        'port_c_scope_7907: {
            strcpy(r0, c.offset(1 as ::core::ffi::c_int as isize));
        }
    } else {
        'port_c_scope_7908: {
            strcpy(r0, s0);
        }
    }
    if show_flag != 0 {
        printf(b"<%s>\n\0" as *const u8 as *const ::core::ffi::c_char, r0);
    }
    if strlen(r0) == 0 as size_t {
        'port_c_scope_7880: {
            return ::core::ptr::null_mut::<::core::ffi::c_char>();
        }
    }
    c = index(r0, '.' as i32);
    if !c.is_null() {
        'port_c_scope_7859: {
            *c = '\0' as i32 as ::core::ffi::c_char;
        }
    }
    if show_flag != 0 {
        printf(b"<%s>\n\0" as *const u8 as *const ::core::ffi::c_char, r0);
    }
    return r0;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stdin: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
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

pub const show_flag: ::core::ffi::c_int = 0;

pub const YOUSO10: ::core::ffi::c_int = 500;
