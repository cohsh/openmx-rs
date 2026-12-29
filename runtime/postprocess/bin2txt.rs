// Original source: source/bin2txt.c.
// /**********************************************************************
//   bin2txt.c:
//
//   Log of bin2txt.c:
//
//     29/Dec/2012  Released by T. Ozaki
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
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn system(__command: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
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
    let mut i: ::core::ffi::c_int = 0;
    if argc < 2 as ::core::ffi::c_int {
        'port_c_scope_5114: {
            printf(b"Invalid argument\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    }
    'port_c_scope_4972: {
        i = 1 as ::core::ffi::c_int;
        while i < argc {
            'port_c_scope_4976: {
                if strstr(
                    *argv.offset(i as isize),
                    b".cube.bin\0" as *const u8 as *const ::core::ffi::c_char,
                ) != NULL.cast()
                {
                    'port_c_scope_4979: {
                        printf(
                            b"converting %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *argv.offset(i as isize),
                        );
                        convert_cube(*argv.offset(i as isize));
                    }
                } else if strstr(
                    *argv.offset(i as isize),
                    b".xsf.bin\0" as *const u8 as *const ::core::ffi::c_char,
                ) != NULL.cast()
                {
                    'port_c_scope_4982: {
                        printf(
                            b"converting %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *argv.offset(i as isize),
                        );
                        convert_xsf(*argv.offset(i as isize));
                    }
                } else if strstr(
                    *argv.offset(i as isize),
                    b".grid.bin\0" as *const u8 as *const ::core::ffi::c_char,
                ) != NULL.cast()
                {
                    'port_c_scope_4985: {
                        printf(
                            b"converting %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *argv.offset(i as isize),
                        );
                        convert_grid(*argv.offset(i as isize));
                    }
                }
            }
            i += 1;
        }
    }
    return 0;
}
#[no_mangle]
pub unsafe extern "C" fn convert_cube(mut fname1: *mut ::core::ffi::c_char) {
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut atomnum: ::core::ffi::c_int = 0;
    let mut Ngrid1: ::core::ffi::c_int = 0;
    let mut Ngrid2: ::core::ffi::c_int = 0;
    let mut Ngrid3: ::core::ffi::c_int = 0;
    let mut Grid_Origin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut fname2: [::core::ffi::c_char; 300] = [0; 300];
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    i = 0 as ::core::ffi::c_int;
    'port_c_scope_3350: {
        p = fname1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
        while p < strstr(fname1, b".bin\0" as *const u8 as *const ::core::ffi::c_char) {
            let fresh0 = i;
            i = i + 1;
            fname2[fresh0 as usize] = *p;
            p = p.offset(1);
        }
    }
    fname2[i as usize] = '\0' as i32 as ::core::ffi::c_char;
    fp1 = fopen(fname1, b"rb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_3354: {
            fp2 = fopen(
                &raw mut fname2 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp2 != NULL.cast() {
                'port_c_scope_3404: {
                    fread(
                        &raw mut clist as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        200 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut clist as *mut ::core::ffi::c_char,
                    );
                    fread(
                        &raw mut clist as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        200 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut clist as *mut ::core::ffi::c_char,
                    );
                    fread(
                        &raw mut atomnum as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fread(
                        (&raw mut Grid_Origin as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp1,
                    );
                    fread(
                        &raw mut Ngrid1 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fread(
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp1,
                    );
                    fread(
                        &raw mut Ngrid2 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fread(
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp1,
                    );
                    fread(
                        &raw mut Ngrid3 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fread(
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        atomnum,
                        Grid_Origin[1 as ::core::ffi::c_int as usize],
                        Grid_Origin[2 as ::core::ffi::c_int as usize],
                        Grid_Origin[3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp2,
                        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1,
                        gtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                        gtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                        gtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp2,
                        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid2,
                        gtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                        gtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                        gtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp2,
                        b"%5d%12.6lf%12.6lf%12.6lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid3,
                        gtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                        gtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                        gtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                    );
                    dlist = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(atomnum as size_t)
                            .wrapping_mul(5 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    fread(
                        dlist as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        (atomnum * 5 as ::core::ffi::c_int) as size_t,
                        fp1,
                    );
                    n = 0 as ::core::ffi::c_int;
                    'port_c_scope_3424: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= atomnum {
                            'port_c_scope_3589: {
                                fprintf(
                                    fp2,
                                    b"%5d%12.6lf%12.6lf%12.6lf%12.6lf\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *dlist.offset(n as isize) as ::core::ffi::c_int,
                                    *dlist.offset((n + 1 as ::core::ffi::c_int) as isize),
                                    *dlist.offset((n + 2 as ::core::ffi::c_int) as isize),
                                    *dlist.offset((n + 3 as ::core::ffi::c_int) as isize),
                                    *dlist.offset((n + 4 as ::core::ffi::c_int) as isize),
                                );
                                n += 5 as ::core::ffi::c_int;
                            }
                            ct_AN += 1;
                        }
                    }
                    free(dlist as *mut ::core::ffi::c_void);
                    dlist = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(Ngrid2 as size_t)
                            .wrapping_mul(Ngrid3 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_3427: {
                        i = 0 as ::core::ffi::c_int;
                        while i < Ngrid1 {
                            'port_c_scope_3447: {
                                fread(
                                    dlist as *mut ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    (Ngrid2 * Ngrid3) as size_t,
                                    fp1,
                                );
                                n = 0 as ::core::ffi::c_int;
                                'port_c_scope_3450: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < Ngrid2 {
                                        'port_c_scope_3454: {
                                            'port_c_scope_3455: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < Ngrid3 {
                                                    'port_c_scope_3477: {
                                                        fprintf(
                                                            fp2,
                                                            b"%13.3E\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *dlist.offset(n as isize),
                                                        );
                                                        n += 1;
                                                        if (k + 1 as ::core::ffi::c_int)
                                                            % 6 as ::core::ffi::c_int
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_3482: {
                                                                fprintf(
                                                                    fp2,
                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                            if Ngrid3 % 6 as ::core::ffi::c_int
                                                != 0 as ::core::ffi::c_int
                                            {
                                                fprintf(
                                                    fp2,
                                                    b"\n\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    free(dlist as *mut ::core::ffi::c_void);
                    fclose(fp2);
                }
            }
            fclose(fp1);
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b"rm %s\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
            system(&raw mut clist as *mut ::core::ffi::c_char);
        }
    } else {
        'port_c_scope_3355: {
            printf(
                b"Failure of reading %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
            exit(0 as ::core::ffi::c_int);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn convert_xsf(mut fname1: *mut ::core::ffi::c_char) {
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut atomnum: ::core::ffi::c_int = 0;
    let mut GridNum: ::core::ffi::c_int = 0;
    let mut Ngrid1: ::core::ffi::c_int = 0;
    let mut Ngrid2: ::core::ffi::c_int = 0;
    let mut Ngrid3: ::core::ffi::c_int = 0;
    let mut Grid_Origin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut xyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut fname2: [::core::ffi::c_char; 300] = [0; 300];
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    i = 0 as ::core::ffi::c_int;
    'port_c_scope_4055: {
        p = fname1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
        while p < strstr(fname1, b".bin\0" as *const u8 as *const ::core::ffi::c_char) {
            let fresh1 = i;
            i = i + 1;
            fname2[fresh1 as usize] = *p;
            p = p.offset(1);
        }
    }
    fname2[i as usize] = '\0' as i32 as ::core::ffi::c_char;
    fp1 = fopen(fname1, b"rb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_4059: {
            fp2 = fopen(
                &raw mut fname2 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp2 != NULL.cast() {
                'port_c_scope_4101: {
                    fread(
                        &raw mut clist as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        200 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut clist as *mut ::core::ffi::c_char,
                    );
                    fread(
                        &raw mut clist as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        200 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut clist as *mut ::core::ffi::c_char,
                    );
                    fread(
                        (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp1,
                    );
                    fread(
                        (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp1,
                    );
                    fread(
                        (&raw mut *(&raw mut tv as *mut [::core::ffi::c_double; 4])
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double
                            as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        3 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                        tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                        tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp2,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                        tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                        tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                    );
                    fprintf(
                        fp2,
                        b" %10.6f %10.6f %10.6f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize],
                        tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize],
                        tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize],
                    );
                    fread(
                        &raw mut atomnum as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fread(
                        &raw mut GridNum as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"PRIMCOORD\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"%4d 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        atomnum + GridNum,
                    );
                    'port_c_scope_4116: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= atomnum {
                            'port_c_scope_4247: {
                                fread(
                                    &raw mut clist as *mut ::core::ffi::c_char
                                        as *mut ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                                    4 as size_t,
                                    fp1,
                                );
                                fread(
                                    (&raw mut xyz as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    3 as size_t,
                                    fp1,
                                );
                                fprintf(
                                    fp2,
                                    b"%s   %8.5f  %8.5f  %8.5f   0.0 0.0 0.0\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut clist as *mut ::core::ffi::c_char,
                                    xyz[1 as ::core::ffi::c_int as usize],
                                    xyz[2 as ::core::ffi::c_int as usize],
                                    xyz[3 as ::core::ffi::c_int as usize],
                                );
                            }
                            ct_AN += 1;
                        }
                    }
                    dlist = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(GridNum as size_t)
                            .wrapping_mul(6 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    fread(
                        dlist as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        (GridNum * 6 as ::core::ffi::c_int) as size_t,
                        fp1,
                    );
                    'port_c_scope_4119: {
                        i = 0 as ::core::ffi::c_int;
                        while i < GridNum {
                            'port_c_scope_4138: {
                                fprintf(
                                    fp2,
                                    b"X %13.3E %13.3E %13.3E %13.3E %13.3E %13.3E\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *dlist.offset((6 as ::core::ffi::c_int * i) as isize),
                                    *dlist.offset(
                                        (6 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int)
                                            as isize,
                                    ),
                                    *dlist.offset(
                                        (6 as ::core::ffi::c_int * i + 2 as ::core::ffi::c_int)
                                            as isize,
                                    ),
                                    *dlist.offset(
                                        (6 as ::core::ffi::c_int * i + 3 as ::core::ffi::c_int)
                                            as isize,
                                    ),
                                    *dlist.offset(
                                        (6 as ::core::ffi::c_int * i + 4 as ::core::ffi::c_int)
                                            as isize,
                                    ),
                                    *dlist.offset(
                                        (6 as ::core::ffi::c_int * i + 5 as ::core::ffi::c_int)
                                            as isize,
                                    ),
                                );
                            }
                            i += 1;
                        }
                    }
                    free(dlist as *mut ::core::ffi::c_void);
                    fclose(fp2);
                }
            }
            fclose(fp1);
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b"rm %s\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
            system(&raw mut clist as *mut ::core::ffi::c_char);
        }
    } else {
        'port_c_scope_4060: {
            printf(
                b"Failure of reading %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
            exit(0 as ::core::ffi::c_int);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn convert_grid(mut fname1: *mut ::core::ffi::c_char) {
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n1: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut Ngrid1: ::core::ffi::c_int = 0;
    let mut Ngrid2: ::core::ffi::c_int = 0;
    let mut Ngrid3: ::core::ffi::c_int = 0;
    let mut Grid_Origin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut fname2: [::core::ffi::c_char; 300] = [0; 300];
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    i = 0 as ::core::ffi::c_int;
    'port_c_scope_4634: {
        p = fname1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
        while p < strstr(fname1, b".bin\0" as *const u8 as *const ::core::ffi::c_char) {
            let fresh2 = i;
            i = i + 1;
            fname2[fresh2 as usize] = *p;
            p = p.offset(1);
        }
    }
    fname2[i as usize] = '\0' as i32 as ::core::ffi::c_char;
    fp1 = fopen(fname1, b"rb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_4638: {
            fp2 = fopen(
                &raw mut fname2 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp2 != NULL.cast() {
                'port_c_scope_4680: {
                    fread(
                        &raw mut Ngrid1 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fread(
                        &raw mut Ngrid2 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    fread(
                        &raw mut Ngrid3 as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                        1 as size_t,
                        fp1,
                    );
                    dlist = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(Ngrid2 as size_t)
                            .wrapping_mul(Ngrid3 as size_t)
                            .wrapping_mul(3 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    n = 0 as ::core::ffi::c_int;
                    'port_c_scope_4686: {
                        n1 = 0 as ::core::ffi::c_int;
                        while n1 < Ngrid1 {
                            'port_c_scope_4705: {
                                fread(
                                    dlist as *mut ::core::ffi::c_void,
                                    ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                    (Ngrid2 * Ngrid3 * 3 as ::core::ffi::c_int) as size_t,
                                    fp1,
                                );
                                i = 0 as ::core::ffi::c_int;
                                'port_c_scope_4708: {
                                    n2 = 0 as ::core::ffi::c_int;
                                    while n2 < Ngrid2 {
                                        'port_c_scope_4712: {
                                            'port_c_scope_4713: {
                                                n3 = 0 as ::core::ffi::c_int;
                                                while n3 < Ngrid3 {
                                                    'port_c_scope_4717: {
                                                        x = *dlist.offset(i as isize);
                                                        i += 1;
                                                        y = *dlist.offset(i as isize);
                                                        i += 1;
                                                        z = *dlist.offset(i as isize);
                                                        i += 1;
                                                        n += 1;
                                                        fprintf(
                                                            fp2,
                                                            b"%5d  %19.12f %19.12f %19.12f\n\0"
                                                                as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            n - 1 as ::core::ffi::c_int,
                                                            x,
                                                            y,
                                                            z,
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
                    free(dlist as *mut ::core::ffi::c_void);
                    fclose(fp2);
                }
            }
            fclose(fp1);
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b"rm %s\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
            system(&raw mut clist as *mut ::core::ffi::c_char);
        }
    } else {
        'port_c_scope_4639: {
            printf(
                b"Failure of reading %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
            exit(0 as ::core::ffi::c_int);
        }
    };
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
