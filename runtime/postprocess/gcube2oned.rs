// Original source: source/gcube2oned.c.
// /**********************************************************************
//   gcube2oned.c
//
//    gcube2oned.c is a program which transforms the data of 3D cube data
//    to an 1D data along a chosen direction by integrating over the
//    remaining 2D.
//
//       Usage:
//
//          ./gcube2oned input.cube
//
//   Log of gcube2onede.c:
//
//      05/Oct./2019  Released by T. Ozaki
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
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
pub const fp_bsize: ::core::ffi::c_int = 1048576 as ::core::ffi::c_int;
pub const Hartree2eV: ::core::ffi::c_double = 27.2113845f64;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut itmp: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut axis: ::core::ffi::c_int = 0;
    let mut atomnum1: ::core::ffi::c_int = 0;
    let mut atomnum2: ::core::ffi::c_int = 0;
    let mut Ngrid1_1: ::core::ffi::c_int = 0;
    let mut Ngrid1_2: ::core::ffi::c_int = 0;
    let mut Ngrid1_3: ::core::ffi::c_int = 0;
    let mut Ngrid2_1: ::core::ffi::c_int = 0;
    let mut Ngrid2_2: ::core::ffi::c_int = 0;
    let mut Ngrid2_3: ::core::ffi::c_int = 0;
    let mut Gxyz1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Gxyz2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut CubeData1: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut CubeData2: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut Grid_Origin1: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Grid_Origin2: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gtv1: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut gtv2: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut dtmp: ::core::ffi::c_double = 0.;
    let mut step: ::core::ffi::c_double = 0.;
    let mut ctmp: [::core::ffi::c_char; 100] = [0; 100];
    let mut buf: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut buf2: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    if argc != 3 as ::core::ffi::c_int {
        'port_c_scope_4314: {
            printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  ./gcube2oned input.cube axis_number\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    axis = atoi(*argv.offset(2 as ::core::ffi::c_int as isize));
    fp1 = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL as *mut FILE {
        'port_c_scope_3813: {
            setvbuf(
                fp1,
                &raw mut fp_buf as *mut ::core::ffi::c_char,
                _IOFBF,
                fp_bsize as size_t,
            );
            fscanf(
                fp1,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp1,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp1,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut atomnum1,
            );
            fscanf(
                fp1,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut Grid_Origin1 as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut Grid_Origin1 as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut Grid_Origin1 as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp1,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Ngrid1_1,
            );
            fscanf(
                fp1,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp1,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Ngrid1_2,
            );
            fscanf(
                fp1,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp1,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Ngrid1_3,
            );
            fscanf(
                fp1,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            Gxyz1 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((atomnum1 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3839: {
                i = 0 as ::core::ffi::c_int;
                while i < atomnum1 + 1 as ::core::ffi::c_int {
                    'port_c_scope_4050: {
                        let fresh0 = &raw mut *Gxyz1.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CubeData1 = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(Ngrid1_1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_3841: {
                i = 0 as ::core::ffi::c_int;
                while i < Ngrid1_1 {
                    'port_c_scope_3977: {
                        let fresh1 = &raw mut *CubeData1.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Ngrid1_2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_3979: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ngrid1_2 {
                                'port_c_scope_3983: {
                                    let fresh2 = &raw mut *(*CubeData1.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh2 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(Ngrid1_3 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_3842: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_3917: {
                        fscanf(
                            fp1,
                            b"%lf %lf %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (*Gxyz1.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            &raw mut dtmp,
                            (*Gxyz1.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*Gxyz1.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*Gxyz1.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_3843: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < Ngrid1_1 {
                    'port_c_scope_3855: {
                        'port_c_scope_3856: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < Ngrid1_2 {
                                'port_c_scope_3860: {
                                    'port_c_scope_3861: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid1_3 {
                                            'port_c_scope_3865: {
                                                fscanf(
                                                    fp1,
                                                    b"%lf\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*(*CubeData1.offset(n1 as isize))
                                                        .offset(n2 as isize))
                                                    .offset(n3 as isize)
                                                        as *mut ::core::ffi::c_double,
                                                );
                                            }
                                            n3 += 1;
                                        }
                                    }
                                }
                                n2 += 1;
                            }
                        }
                    }
                    n1 += 1;
                }
            }
            fclose(fp1);
        }
    } else {
        'port_c_scope_3814: {
            printf(
                b"error in scanfing %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    step = BohrR
        * sqrt(
            gtv1[axis as usize][1 as ::core::ffi::c_int as usize]
                * gtv1[axis as usize][1 as ::core::ffi::c_int as usize]
                + gtv1[axis as usize][2 as ::core::ffi::c_int as usize]
                    * gtv1[axis as usize][2 as ::core::ffi::c_int as usize]
                + gtv1[axis as usize][3 as ::core::ffi::c_int as usize]
                    * gtv1[axis as usize][3 as ::core::ffi::c_int as usize],
        );
    if axis == 1 as ::core::ffi::c_int {
        'port_c_scope_3467: {
            'port_c_scope_3654: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < Ngrid1_1 {
                    'port_c_scope_3658: {
                        let mut sum: ::core::ffi::c_double = 0.0f64;
                        'port_c_scope_3660: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < Ngrid1_2 {
                                'port_c_scope_3690: {
                                    'port_c_scope_3691: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid1_3 {
                                            'port_c_scope_3695: {
                                                sum += *(*(*CubeData1.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                            }
                                            n3 += 1;
                                        }
                                    }
                                }
                                n2 += 1;
                            }
                        }
                        printf(
                            b"%5d %18.15f %18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            n1,
                            step * n1 as ::core::ffi::c_double,
                            sum / (n2 * n3) as ::core::ffi::c_double,
                        );
                    }
                    n1 += 1;
                }
            }
        }
    } else if axis == 2 as ::core::ffi::c_int {
        'port_c_scope_3470: {
            'port_c_scope_3568: {
                n2 = 0 as ::core::ffi::c_int;
                while n2 < Ngrid1_2 {
                    'port_c_scope_3572: {
                        let mut sum: ::core::ffi::c_double = 0.0f64;
                        'port_c_scope_3574: {
                            n1 = 0 as ::core::ffi::c_int;
                            while n1 < Ngrid1_1 {
                                'port_c_scope_3604: {
                                    'port_c_scope_3605: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid1_3 {
                                            'port_c_scope_3609: {
                                                sum += *(*(*CubeData1.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                            }
                                            n3 += 1;
                                        }
                                    }
                                }
                                n1 += 1;
                            }
                        }
                        printf(
                            b"%5d %18.15f %18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            n1,
                            step * n2 as ::core::ffi::c_double,
                            sum / (n1 * n3) as ::core::ffi::c_double,
                        );
                    }
                    n2 += 1;
                }
            }
        }
    } else if axis == 3 as ::core::ffi::c_int {
        'port_c_scope_3473: {
            'port_c_scope_3474: {
                n3 = 0 as ::core::ffi::c_int;
                while n3 < Ngrid1_3 {
                    'port_c_scope_3478: {
                        let mut sum: ::core::ffi::c_double = 0.0f64;
                        'port_c_scope_3480: {
                            n1 = 0 as ::core::ffi::c_int;
                            while n1 < Ngrid1_1 {
                                'port_c_scope_3516: {
                                    'port_c_scope_3517: {
                                        n2 = 0 as ::core::ffi::c_int;
                                        while n2 < Ngrid1_2 {
                                            'port_c_scope_3521: {
                                                sum += *(*(*CubeData1.offset(n1 as isize))
                                                    .offset(n2 as isize))
                                                .offset(n3 as isize);
                                            }
                                            n2 += 1;
                                        }
                                    }
                                }
                                n1 += 1;
                            }
                        }
                        printf(
                            b"%5d %18.15f %18.15f\n\0" as *const u8 as *const ::core::ffi::c_char,
                            n1,
                            step * n3 as ::core::ffi::c_double,
                            sum / (n1 * n2) as ::core::ffi::c_double,
                        );
                    }
                    n3 += 1;
                }
            }
        }
    }
    'port_c_scope_3363: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum1 + 1 as ::core::ffi::c_int {
            'port_c_scope_3442: {
                free(*Gxyz1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Gxyz1 as *mut ::core::ffi::c_void);
    'port_c_scope_3365: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1_1 {
            'port_c_scope_3380: {
                'port_c_scope_3381: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid1_2 {
                        'port_c_scope_3397: {
                            free(*(*CubeData1.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CubeData1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CubeData1 as *mut ::core::ffi::c_void);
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
