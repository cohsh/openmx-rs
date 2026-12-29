// Original source: source/cube2xsf.c.
// /**********************************************************************
//   cube2xsf.c:
//
//   Log of cube2xsf.c:
//
//     30/Jun/2015  Released by Mitsuaki Kawamura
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
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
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
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    if argc < 2 as ::core::ffi::c_int {
        'port_c_scope_5831: {
            printf(b"\nUsage : \n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"$ cube2xsf {prefix1}.cube {prefix2}.cube {prefix3}.cube ... \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"$ cube2xsf {prefix1}.cube.bin {prefix2}.cube.bin, {prefix3}.cube.bin ... \n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"Then {prefix1}.xsf, {prefix2}.xsf, {prefix3}.xsf ... are generated. \n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    'port_c_scope_5733: {
        i = 1 as ::core::ffi::c_int;
        while i < argc {
            'port_c_scope_5737: {
                if strstr(
                    *argv.offset(i as isize),
                    b".cube.bin\0" as *const u8 as *const ::core::ffi::c_char,
                ) != NULL.cast()
                {
                    'port_c_scope_5740: {
                        printf(
                            b"converting %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *argv.offset(i as isize),
                        );
                        cube2xsf_bin(*argv.offset(i as isize));
                    }
                } else if strstr(
                    *argv.offset(i as isize),
                    b".cube\0" as *const u8 as *const ::core::ffi::c_char,
                ) != NULL.cast()
                {
                    'port_c_scope_5743: {
                        printf(
                            b"converting %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *argv.offset(i as isize),
                        );
                        cube2xsf(*argv.offset(i as isize));
                    }
                }
            }
            i += 1;
        }
    }
    return 0;
}
unsafe extern "C" fn cube2xsf(mut fname1: *mut ::core::ffi::c_char) {
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut atomnum: ::core::ffi::c_int = 0;
    let mut Ngrid1: ::core::ffi::c_int = 0;
    let mut Ngrid2: ::core::ffi::c_int = 0;
    let mut Ngrid3: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut Grid_Origin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut Gxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut charge: ::core::ffi::c_double = 0.;
    let mut clist: [::core::ffi::c_char; 300] = [0; 300];
    let mut fname2: [::core::ffi::c_char; 300] = [0; 300];
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut dlist: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    i = 0 as ::core::ffi::c_int;
    'port_c_scope_4564: {
        p = fname1.offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char;
        while p < strstr(
            fname1,
            b".cube\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            let fresh1 = i;
            i = i + 1;
            fname2[fresh1 as usize] = *p;
            p = p.offset(1);
        }
    }
    sprintf(
        (&raw mut fname2 as *mut ::core::ffi::c_char).offset(i as isize)
            as *mut ::core::ffi::c_char,
        b".xsf\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp1 = fopen(fname1, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_4568: {
            fp2 = fopen(
                &raw mut fname2 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp2 != NULL.cast() {
                'port_c_scope_4603: {
                    fgets(
                        &raw mut clist as *mut ::core::ffi::c_char,
                        300 as ::core::ffi::c_int,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"#%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut clist as *mut ::core::ffi::c_char,
                    );
                    fgets(
                        &raw mut clist as *mut ::core::ffi::c_char,
                        300 as ::core::ffi::c_int,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"#%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut clist as *mut ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fscanf(
                        fp1,
                        b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut atomnum,
                        (&raw mut Grid_Origin as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut Grid_Origin as *mut ::core::ffi::c_double)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut Grid_Origin as *mut ::core::ffi::c_double)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                    );
                    fscanf(
                        fp1,
                        b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut Ngrid1,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                    );
                    fscanf(
                        fp1,
                        b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut Ngrid2,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                    );
                    fscanf(
                        fp1,
                        b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut Ngrid3,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        (&raw mut *(&raw mut gtv as *mut [::core::ffi::c_double; 4])
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"CONVVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"PRIMCOORD\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"%2d  1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        atomnum,
                    );
                    'port_c_scope_4623: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= atomnum {
                            'port_c_scope_5062: {
                                fscanf(
                                    fp1,
                                    b"%d %lf %lf %lf %lf\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut spe,
                                    &raw mut charge,
                                    (&raw mut Gxyz as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut Gxyz as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut Gxyz as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                fprintf(
                                    fp2,
                                    b"%3d  %12.6lf%12.6lf%12.6lf\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    spe,
                                    (Gxyz[1 as ::core::ffi::c_int as usize]
                                        - Grid_Origin[1 as ::core::ffi::c_int as usize])
                                        * BohrR,
                                    (Gxyz[2 as ::core::ffi::c_int as usize]
                                        - Grid_Origin[2 as ::core::ffi::c_int as usize])
                                        * BohrR,
                                    (Gxyz[3 as ::core::ffi::c_int as usize]
                                        - Grid_Origin[3 as ::core::ffi::c_int as usize])
                                        * BohrR,
                                );
                            }
                            ct_AN += 1;
                        }
                    }
                    fprintf(
                        fp2,
                        b"BEGIN_BLOCK_DATAGRID_3D\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"Transmission eigenchannel\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"DATAGRID_3D_UNKNOWN\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"%12d %12d %12d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 + 1 as ::core::ffi::c_int,
                        Ngrid2 + 1 as ::core::ffi::c_int,
                        Ngrid3 + 1 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        0.0f64,
                        0.0f64,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    dlist = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(Ngrid1 as size_t)
                            .wrapping_mul(Ngrid2 as size_t)
                            .wrapping_mul(Ngrid3 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_4633: {
                        i = 0 as ::core::ffi::c_int;
                        while i < Ngrid1 * Ngrid2 * Ngrid3 {
                            'port_c_scope_4812: {
                                fscanf(
                                    fp1,
                                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    dlist.offset(i as isize) as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_4634: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= Ngrid3 {
                            'port_c_scope_4669: {
                                'port_c_scope_4670: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= Ngrid2 {
                                        'port_c_scope_4674: {
                                            'port_c_scope_4675: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i <= Ngrid1 {
                                                    'port_c_scope_4698: {
                                                        ii = i % Ngrid1;
                                                        jj = j % Ngrid2;
                                                        kk = k % Ngrid3;
                                                        n = ii * Ngrid2 * Ngrid3 + jj * Ngrid3 + kk;
                                                        fprintf(
                                                            fp2,
                                                            b"%13.3E\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *dlist.offset(n as isize),
                                                        );
                                                        if (i + 1 as ::core::ffi::c_int)
                                                            % 6 as ::core::ffi::c_int
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_4706: {
                                                                fprintf(
                                                                    fp2,
                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            if (Ngrid1 + 1 as ::core::ffi::c_int)
                                                % 6 as ::core::ffi::c_int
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
                            k += 1;
                        }
                    }
                    free(dlist as *mut ::core::ffi::c_void);
                    fprintf(
                        fp2,
                        b"END_DATAGRID_3D \n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"END_BLOCK_DATAGRID_3D \n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fclose(fp2);
                }
            }
            fclose(fp1);
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b"rm %s\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
        }
    } else {
        'port_c_scope_4569: {
            printf(
                b"Failure of reading %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
            exit(0 as ::core::ffi::c_int);
        }
    };
}
unsafe extern "C" fn cube2xsf_bin(mut fname1: *mut ::core::ffi::c_char) {
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut kk: ::core::ffi::c_int = 0;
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
        while p < strstr(
            fname1,
            b".cube.bin\0" as *const u8 as *const ::core::ffi::c_char,
        ) {
            let fresh0 = i;
            i = i + 1;
            fname2[fresh0 as usize] = *p;
            p = p.offset(1);
        }
    }
    sprintf(
        (&raw mut fname2 as *mut ::core::ffi::c_char).offset(i as isize)
            as *mut ::core::ffi::c_char,
        b".xsf\0" as *const u8 as *const ::core::ffi::c_char,
    );
    fp1 = fopen(fname1, b"rb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp1 != NULL.cast() {
        'port_c_scope_3354: {
            fp2 = fopen(
                &raw mut fname2 as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if fp2 != NULL.cast() {
                'port_c_scope_3396: {
                    fread(
                        &raw mut clist as *mut ::core::ffi::c_char as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_char>() as size_t,
                        200 as size_t,
                        fp1,
                    );
                    fprintf(
                        fp2,
                        b"#%s\0" as *const u8 as *const ::core::ffi::c_char,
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
                        b"#%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut clist as *mut ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"CRYSTAL\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"PRIMVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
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
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"CONVVEC\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"PRIMCOORD\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"%2d  1\n\0" as *const u8 as *const ::core::ffi::c_char,
                        atomnum,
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
                    'port_c_scope_3423: {
                        ct_AN = 1 as ::core::ffi::c_int;
                        while ct_AN <= atomnum {
                            'port_c_scope_3870: {
                                fprintf(
                                    fp2,
                                    b"%3d  %12.6lf%12.6lf%12.6lf\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *dlist.offset(n as isize) as ::core::ffi::c_int,
                                    (*dlist.offset((n + 2 as ::core::ffi::c_int) as isize)
                                        - Grid_Origin[1 as ::core::ffi::c_int as usize])
                                        * BohrR,
                                    (*dlist.offset((n + 3 as ::core::ffi::c_int) as isize)
                                        - Grid_Origin[2 as ::core::ffi::c_int as usize])
                                        * BohrR,
                                    (*dlist.offset((n + 4 as ::core::ffi::c_int) as isize)
                                        - Grid_Origin[3 as ::core::ffi::c_int as usize])
                                        * BohrR,
                                );
                                n += 5 as ::core::ffi::c_int;
                            }
                            ct_AN += 1;
                        }
                    }
                    free(dlist as *mut ::core::ffi::c_void);
                    fprintf(
                        fp2,
                        b"BEGIN_BLOCK_DATAGRID_3D\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"Transmission eigenchannel\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"DATAGRID_3D_UNKNOWN\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"%12d %12d %12d\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 + 1 as ::core::ffi::c_int,
                        Ngrid2 + 1 as ::core::ffi::c_int,
                        Ngrid3 + 1 as ::core::ffi::c_int,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        0.0f64,
                        0.0f64,
                        0.0f64,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid1 as ::core::ffi::c_double
                            * gtv[1 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid2 as ::core::ffi::c_double
                            * gtv[2 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    fprintf(
                        fp2,
                        b"%20.12le%20.12le%20.12le\n\0" as *const u8 as *const ::core::ffi::c_char,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize]
                            * BohrR,
                        Ngrid3 as ::core::ffi::c_double
                            * gtv[3 as ::core::ffi::c_int as usize]
                                [3 as ::core::ffi::c_int as usize]
                            * BohrR,
                    );
                    dlist = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(Ngrid1 as size_t)
                            .wrapping_mul(Ngrid2 as size_t)
                            .wrapping_mul(Ngrid3 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    fread(
                        dlist as *mut ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        (Ngrid1 * Ngrid2 * Ngrid3) as size_t,
                        fp1,
                    );
                    'port_c_scope_3435: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= Ngrid3 {
                            'port_c_scope_3473: {
                                'port_c_scope_3474: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= Ngrid2 {
                                        'port_c_scope_3478: {
                                            'port_c_scope_3479: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i <= Ngrid1 {
                                                    'port_c_scope_3503: {
                                                        ii = i % Ngrid1;
                                                        jj = j % Ngrid2;
                                                        kk = k % Ngrid3;
                                                        n = ii * Ngrid2 * Ngrid3 + jj * Ngrid3 + kk;
                                                        fprintf(
                                                            fp2,
                                                            b"%13.3E\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *dlist.offset(n as isize),
                                                        );
                                                        if (i + 1 as ::core::ffi::c_int)
                                                            % 6 as ::core::ffi::c_int
                                                            == 0 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_3511: {
                                                                fprintf(
                                                                    fp2,
                                                                    b"\n\0" as *const u8 as *const ::core::ffi::c_char,
                                                                );
                                                            }
                                                        }
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            if (Ngrid1 + 1 as ::core::ffi::c_int)
                                                % 6 as ::core::ffi::c_int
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
                            k += 1;
                        }
                    }
                    free(dlist as *mut ::core::ffi::c_void);
                    fprintf(
                        fp2,
                        b"END_DATAGRID_3D \n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fprintf(
                        fp2,
                        b"END_BLOCK_DATAGRID_3D \n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    fclose(fp2);
                }
            }
            fclose(fp1);
            sprintf(
                &raw mut clist as *mut ::core::ffi::c_char,
                b"rm %s\0" as *const u8 as *const ::core::ffi::c_char,
                fname1,
            );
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
