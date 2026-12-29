// Original source: source/diff_gcube.c.
// /**********************************************************************
//   diff_gcube.c
//
//      diff_gcube.c is a program which calculates the difference between
//      two densities stored in Gaussian cube files, and output the result
//      to a file in the Gaussian cube format.
//
//       Usage:
//
//          ./diff_gcube input1.cube input2.cube output.cube
//
//       Definition of difference:
//
//          input1 - input2 = output
//
//   Log of diff_gcube.c:
//
//      19/Apr/2004  Released by T.Ozaki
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
    if argc != 4 as ::core::ffi::c_int {
        'port_c_scope_5215: {
            printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  ./diff_gcube input1.cube input2.cube output.cube\n\0" as *const u8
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
        'port_c_scope_4757: {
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
            'port_c_scope_4782: {
                i = 0 as ::core::ffi::c_int;
                while i < atomnum1 + 1 as ::core::ffi::c_int {
                    'port_c_scope_4986: {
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
            'port_c_scope_4784: {
                i = 0 as ::core::ffi::c_int;
                while i < Ngrid1_1 {
                    'port_c_scope_4914: {
                        let fresh1 = &raw mut *CubeData1.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Ngrid1_2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_4916: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ngrid1_2 {
                                'port_c_scope_4920: {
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
            'port_c_scope_4785: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_4856: {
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
            'port_c_scope_4786: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < Ngrid1_1 {
                    'port_c_scope_4796: {
                        'port_c_scope_4797: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < Ngrid1_2 {
                                'port_c_scope_4801: {
                                    'port_c_scope_4802: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid1_3 {
                                            'port_c_scope_4806: {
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
        'port_c_scope_4758: {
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
        'port_c_scope_3940: {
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
            'port_c_scope_3965: {
                i = 0 as ::core::ffi::c_int;
                while i < atomnum2 + 1 as ::core::ffi::c_int {
                    'port_c_scope_4526: {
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
            'port_c_scope_3967: {
                i = 0 as ::core::ffi::c_int;
                while i < Ngrid2_1 {
                    'port_c_scope_4453: {
                        let fresh4 = &raw mut *CubeData2.offset(i as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Ngrid2_2 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_4455: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Ngrid2_2 {
                                'port_c_scope_4459: {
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
                'port_c_scope_4432: {
                    printf(
                        b"Found a difference in the number of grid on a-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if Ngrid1_2 != Ngrid2_2 {
                'port_c_scope_4416: {
                    printf(
                        b"Found a difference in the number of grid on b-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if Ngrid1_3 != Ngrid2_3 {
                'port_c_scope_4399: {
                    printf(
                        b"Found a difference in the number of grid on c-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if atomnum1 != atomnum2 {
                'port_c_scope_4382: {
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
                'port_c_scope_4360: {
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
                'port_c_scope_4338: {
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
                'port_c_scope_4314: {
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
                'port_c_scope_4247: {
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
                'port_c_scope_4180: {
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
                'port_c_scope_4110: {
                    printf(
                        b"Found a difference in the vector of c-axis\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po = 1 as ::core::ffi::c_int;
                }
            }
            'port_c_scope_3979: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum2 {
                    'port_c_scope_4053: {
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
            'port_c_scope_3980: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < Ngrid2_1 {
                    'port_c_scope_3991: {
                        'port_c_scope_3992: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < Ngrid2_2 {
                                'port_c_scope_3996: {
                                    'port_c_scope_3997: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid2_3 {
                                            'port_c_scope_4001: {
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
        'port_c_scope_3941: {
            printf(
                b"error in reading %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(2 as ::core::ffi::c_int as isize),
            );
        }
    }
    fp1 = fopen(
        *argv.offset(3 as ::core::ffi::c_int as isize),
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp1 != NULL.cast::<FILE>() {
        'port_c_scope_3564: {
            fprintf(
                fp1,
                b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut ctmp as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp1,
                b"%5d %12.6f %12.6f %12.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                atomnum1,
                Grid_Origin1[1 as ::core::ffi::c_int as usize],
                Grid_Origin1[2 as ::core::ffi::c_int as usize],
                Grid_Origin1[3 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b"%5d %12.6f %12.6f %12.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Ngrid1_1,
                gtv1[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                gtv1[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                gtv1[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b"%5d %12.6f %12.6f %12.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Ngrid1_2,
                gtv1[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                gtv1[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                gtv1[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            fprintf(
                fp1,
                b"%5d %12.6f %12.6f %12.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                Ngrid1_3,
                gtv1[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                gtv1[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                gtv1[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
            );
            'port_c_scope_3585: {
                i = 1 as ::core::ffi::c_int;
                while i <= atomnum1 {
                    'port_c_scope_3714: {
                        fprintf(
                            fp1,
                            b"%5.0f %12.6f %12.6f %12.6f %12.6f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*Gxyz1.offset(i as isize)).offset(0 as ::core::ffi::c_int as isize),
                            0.0f64,
                            *(*Gxyz1.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize),
                            *(*Gxyz1.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize),
                            *(*Gxyz1.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize),
                        );
                    }
                    i += 1;
                }
            }
            'port_c_scope_3586: {
                n1 = 0 as ::core::ffi::c_int;
                while n1 < Ngrid1_1 {
                    'port_c_scope_3598: {
                        'port_c_scope_3599: {
                            n2 = 0 as ::core::ffi::c_int;
                            while n2 < Ngrid1_2 {
                                'port_c_scope_3603: {
                                    'port_c_scope_3604: {
                                        n3 = 0 as ::core::ffi::c_int;
                                        while n3 < Ngrid1_3 {
                                            'port_c_scope_3626: {
                                                fprintf(
                                                    fp1,
                                                    b"%13.3E\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    *(*(*CubeData1.offset(n1 as isize))
                                                        .offset(n2 as isize))
                                                    .offset(n3 as isize)
                                                        - *(*(*CubeData2.offset(n1 as isize))
                                                            .offset(n2 as isize))
                                                        .offset(n3 as isize),
                                                );
                                                if (n3 + 1 as ::core::ffi::c_int)
                                                    % 6 as ::core::ffi::c_int
                                                    == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_3630: {
                                                        fprintf(
                                                            fp1,
                                                            b"\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                            }
                                            n3 += 1;
                                        }
                                    }
                                    if Ngrid1_3 % 6 as ::core::ffi::c_int != 0 as ::core::ffi::c_int
                                    {
                                        fprintf(
                                            fp1,
                                            b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                        );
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
        'port_c_scope_3565: {
            printf(
                b"error in saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *argv.offset(3 as ::core::ffi::c_int as isize),
            );
        }
    }
    'port_c_scope_3362: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum1 + 1 as ::core::ffi::c_int {
            'port_c_scope_3539: {
                free(*Gxyz1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Gxyz1 as *mut ::core::ffi::c_void);
    'port_c_scope_3364: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid1_1 {
            'port_c_scope_3479: {
                'port_c_scope_3480: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid1_2 {
                        'port_c_scope_3495: {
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
    'port_c_scope_3366: {
        i = 0 as ::core::ffi::c_int;
        while i < atomnum2 + 1 as ::core::ffi::c_int {
            'port_c_scope_3445: {
                free(*Gxyz2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Gxyz2 as *mut ::core::ffi::c_void);
    'port_c_scope_3368: {
        i = 0 as ::core::ffi::c_int;
        while i < Ngrid2_1 {
            'port_c_scope_3383: {
                'port_c_scope_3384: {
                    j = 0 as ::core::ffi::c_int;
                    while j < Ngrid2_2 {
                        'port_c_scope_3400: {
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
