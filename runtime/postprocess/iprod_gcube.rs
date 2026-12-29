// Original source: source/iprod_gcube.c.
// /**********************************************************************
//   iprod_gcube.c
//
//      iprod_gcube.c is a program which calculates the inner product of
//      two funtions expressed in the Gaussian cube format.
//
//       Usage:
//
//          ./iprod_gcube input1.cube input2.cube
//
//   Log of iprod_gcube.c:
//
//      20/March/2023  Released by T. Ozaki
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
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
    static mut i: ::core::ffi::c_int = 0;
    static mut j: ::core::ffi::c_int = 0;
    static mut itmp: ::core::ffi::c_int = 0;
    static mut n1: ::core::ffi::c_int = 0;
    static mut n2: ::core::ffi::c_int = 0;
    static mut n3: ::core::ffi::c_int = 0;
    static mut po: ::core::ffi::c_int = 0;
    static mut atomnum1: ::core::ffi::c_int = 0;
    static mut atomnum2: ::core::ffi::c_int = 0;
    static mut Ngrid1_1: ::core::ffi::c_int = 0;
    static mut Ngrid1_2: ::core::ffi::c_int = 0;
    static mut Ngrid1_3: ::core::ffi::c_int = 0;
    static mut Ngrid2_1: ::core::ffi::c_int = 0;
    static mut Ngrid2_2: ::core::ffi::c_int = 0;
    static mut Ngrid2_3: ::core::ffi::c_int = 0;
    static mut Gxyz1: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut Gxyz2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    static mut CubeData1: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut CubeData2: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    static mut Grid_Origin1: [::core::ffi::c_double; 4] = [0.; 4];
    static mut Grid_Origin2: [::core::ffi::c_double; 4] = [0.; 4];
    static mut gtv1: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    static mut gtv2: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    static mut dtmp: ::core::ffi::c_double = 0.;
    static mut ctmp: [::core::ffi::c_char; 100] = [0; 100];
    let mut buf: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut buf2: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_buf: [::core::ffi::c_char; fp_bsize as usize] = [0; fp_bsize as usize];
    if argc != 3 as ::core::ffi::c_int {
        'port_c_scope_5129: {
            printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  ./iprod_gcube input1.cube input2.cube\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    fp1 = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast::<FILE>() {
        'port_c_scope_4670: {
            #[cfg(xt3)]
            crate::gcube2oned::setvbuf(
                fp1.cast(),
                fp_buf.as_mut_ptr(),
                crate::gcube2oned::_IOFBF,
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
            'port_c_scope_4695: {
                i = 0 as ::core::ffi::c_int;
                while i < atomnum1 + 1 as ::core::ffi::c_int {
                    'port_c_scope_4900: {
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
            'port_c_scope_4697: {
                i = 0 as ::core::ffi::c_int;
                while i < Ngrid1_1 {
                    'port_c_scope_4828: {
                        let fresh1 = &raw mut *CubeData1.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Ngrid1_2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_4830: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ngrid1_2 {
                                'port_c_scope_4834: {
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
            'port_c_scope_4698: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_4770: {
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
            'port_c_scope_4699: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < Ngrid1_1 {
                    'port_c_scope_4710: {
                        'port_c_scope_4711: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < Ngrid1_2 {
                                'port_c_scope_4715: {
                                    'port_c_scope_4716: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid1_3 {
                                            'port_c_scope_4720: {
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
        'port_c_scope_4671: {
            printf(
                b"error in scanfing %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(1 as ::core::ffi::c_int as isize),
            );
        }
    }
    fp2 = fopen(
        *argv.offset(2 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp2 != NULL.cast::<FILE>() {
        'port_c_scope_3844: {
            fscanf(
                fp2,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp2,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp as *mut ::core::ffi::c_char,
            );
            fscanf(
                fp2,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut atomnum2,
            );
            fscanf(
                fp2,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut Grid_Origin2 as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut Grid_Origin2 as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut Grid_Origin2 as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp2,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Ngrid2_1,
            );
            fscanf(
                fp2,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp2,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Ngrid2_2,
            );
            fscanf(
                fp2,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            fscanf(
                fp2,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut Ngrid2_3,
            );
            fscanf(
                fp2,
                b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                (&raw mut *(&raw mut gtv2 as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double)
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            );
            Gxyz2 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((atomnum2 + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_3869: {
                i = 0 as ::core::ffi::c_int;
                while i < atomnum2 + 1 as ::core::ffi::c_int {
                    'port_c_scope_4434: {
                        let fresh3 = &raw mut *Gxyz2.offset(i as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CubeData2 = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(Ngrid2_1 as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_3871: {
                i = 0 as ::core::ffi::c_int;
                while i < Ngrid2_1 {
                    'port_c_scope_4361: {
                        let fresh4 = &raw mut *CubeData2.offset(i as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Ngrid2_2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_4363: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ngrid2_2 {
                                'port_c_scope_4367: {
                                    let fresh5 = &raw mut *(*CubeData2.offset(i as isize))
                                        .offset(j as isize);
                                    *fresh5 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(Ngrid2_3 as size_t),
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
            po = 0 as ::core::ffi::c_int;
            if Ngrid1_1 != Ngrid2_1 {
                'port_c_scope_4340: {
                    printf(
                        b"Found a difference in the number of grid on a-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if Ngrid1_2 != Ngrid2_2 {
                'port_c_scope_4324: {
                    printf(
                        b"Found a difference in the number of grid on b-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if Ngrid1_3 != Ngrid2_3 {
                'port_c_scope_4307: {
                    printf(
                        b"Found a difference in the number of grid on c-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if atomnum1 != atomnum2 {
                'port_c_scope_4290: {
                    printf(
                        b"Found a difference in the number of atoms\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if Grid_Origin1[1 as ::core::ffi::c_int as usize]
                != Grid_Origin2[1 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_4268: {
                    printf(
                        b"Found a difference in x-coordinate of the origin\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if Grid_Origin1[2 as ::core::ffi::c_int as usize]
                != Grid_Origin2[2 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_4246: {
                    printf(
                        b"Found a difference in y-coordinate of the origin\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if Grid_Origin1[3 as ::core::ffi::c_int as usize]
                != Grid_Origin2[3 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_4221: {
                    printf(
                        b"Found a difference in z-coordinate of the origin\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if gtv1[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                != gtv2[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                || gtv1[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    != gtv2[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                || gtv1[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    != gtv2[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_4154: {
                    printf(
                        b"Found a difference in the vector of a-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if gtv1[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                != gtv2[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                || gtv1[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    != gtv2[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                || gtv1[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    != gtv2[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_4087: {
                    printf(
                        b"Found a difference in the vector of b-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if gtv1[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                != gtv2[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                || gtv1[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    != gtv2[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                || gtv1[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    != gtv2[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            {
                'port_c_scope_4017: {
                    printf(
                        b"Found a difference in the vector of c-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            'port_c_scope_3883: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum2 {
                    'port_c_scope_3959: {
                        fscanf(
                            fp2,
                            b"%lf %lf %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (*Gxyz2.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            &raw mut dtmp,
                            (*Gxyz2.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*Gxyz2.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*Gxyz2.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_3884: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < Ngrid2_1 {
                    'port_c_scope_3896: {
                        'port_c_scope_3897: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < Ngrid2_2 {
                                'port_c_scope_3901: {
                                    'port_c_scope_3902: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid2_3 {
                                            'port_c_scope_3906: {
                                                fscanf(
                                                    fp2,
                                                    b"%lf\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    (*(*CubeData2.offset(n1 as isize))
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
            fclose(fp2);
        }
    } else {
        'port_c_scope_3845: {
            printf(
                b"error in reading %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(2 as ::core::ffi::c_int as isize),
            );
        }
    }
    let mut CellV_grid: ::core::ffi::c_double = 0.;
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut sum: ::core::ffi::c_double = 0.;
    Cross_Product(
        &raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CellV_grid = fabs(Dot_Product(
        &raw mut *(&raw mut gtv1 as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    ));
    sum = 0.0f64;
    'port_c_scope_3509: {
        n1 = 0 as ::core::ffi::c_int;
        while n1 < Ngrid1_1 {
            'port_c_scope_3731: {
                'port_c_scope_3732: {
                    n2 = 0 as ::core::ffi::c_int;
                    while n2 < Ngrid1_2 {
                        'port_c_scope_3736: {
                            'port_c_scope_3737: {
                                n3 = 0 as ::core::ffi::c_int;
                                while n3 < Ngrid1_3 {
                                    'port_c_scope_3741: {
                                        sum += *(*(*CubeData1.offset(n1 as isize))
                                            .offset(n2 as isize))
                                        .offset(n3 as isize)
                                            * *(*(*CubeData2.offset(n1 as isize))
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
            }
            n1 += 1;
        }
    }
    sum *= CellV_grid;
    printf(
        b"The inner product: %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        sum,
    );
    'port_c_scope_3512: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum1 + 1 as ::core::ffi::c_int {
            'port_c_scope_3689: {
                free(*Gxyz1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Gxyz1 as *mut ::core::ffi::c_void);
    'port_c_scope_3514: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1_1 {
            'port_c_scope_3629: {
                'port_c_scope_3630: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid1_2 {
                        'port_c_scope_3645: {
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
    'port_c_scope_3516: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum2 + 1 as ::core::ffi::c_int {
            'port_c_scope_3595: {
                free(*Gxyz2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Gxyz2 as *mut ::core::ffi::c_void);
    'port_c_scope_3518: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid2_1 {
            'port_c_scope_3533: {
                'port_c_scope_3534: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2_2 {
                        'port_c_scope_3550: {
                            free(*(*CubeData2.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CubeData2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CubeData2 as *mut ::core::ffi::c_void);
    return 0;
}
pub unsafe extern "C" fn Cross_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
    mut c: *mut ::core::ffi::c_double,
) {
    *c.offset(1 as ::core::ffi::c_int as isize) = *a.offset(2 as ::core::ffi::c_int as isize)
        * *b.offset(3 as ::core::ffi::c_int as isize)
        - *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize);
    *c.offset(2 as ::core::ffi::c_int as isize) = *a.offset(3 as ::core::ffi::c_int as isize)
        * *b.offset(1 as ::core::ffi::c_int as isize)
        - *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    *c.offset(3 as ::core::ffi::c_int as isize) = *a.offset(1 as ::core::ffi::c_int as isize)
        * *b.offset(2 as ::core::ffi::c_int as isize)
        - *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize);
}
pub unsafe extern "C" fn Dot_Product(
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut sum: ::core::ffi::c_double = 0.;
    sum = *a.offset(1 as ::core::ffi::c_int as isize) * *b.offset(1 as ::core::ffi::c_int as isize)
        + *a.offset(2 as ::core::ffi::c_int as isize) * *b.offset(2 as ::core::ffi::c_int as isize)
        + *a.offset(3 as ::core::ffi::c_int as isize) * *b.offset(3 as ::core::ffi::c_int as isize);
    return sum;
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

pub const fp_bsize: ::core::ffi::c_int = 1048576;
