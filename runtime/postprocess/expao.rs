// Original source: source/expao.c.
// /**********************************************************************
//   expao.c:
//
//      expao.c is a program which creats a new PAO file by merging two
//      PAO files.
//
//       Compile:
//
//           gcc expao.c -o expao
//
//       Usage:
//
//          ./expao In1.pao In2.pao Out.pao
//
//          Then, you will be interactively asked as
//
//          How many PAOs do you employ from In2.pao with L= 0 (Max: 5) :    2
//          which means that PAOs with L= 0 consist of In1.pao (0 to  2) and In2.pao (0 to  1)
//
//          How many PAOs do you employ from In2.pao with L= 1 (Max: 5) :    1
//          which means that PAOs with L= 1 consist of In1.pao (0 to  3) and In2.pao (0 to  0)
//
//          How many PAOs do you employ from In2.pao with L= 2 (Max: 5) :    3
//          which means that PAOs with L= 2 consist of In1.pao (0 to  1) and In2.pao (0 to  2)
//
//          How many PAOs do you employ from In2.pao with L= 3 (Max: 5) :    2
//          which means that PAOs with L= 3 consist of In1.pao (0 to  2) and In2.pao (0 to  1)
//
//       Input: In1.pao, In2.pao
//       Output: Out.pao
//
//   Log of expao.c:
//
//      27/Aug/2010  Released by T.Ozaki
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
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn rewind(__stream: *mut FILE);
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strncmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn strstr(
        __haystack: *const ::core::ffi::c_char,
        __needle: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strncasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn tolower(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn toupper(_: ::core::ffi::c_int) -> ::core::ffi::c_int;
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
pub const SEEK_END: ::core::ffi::c_int = 2 as ::core::ffi::c_int;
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
pub const MAXNEST: ::core::ffi::c_int = 14 as ::core::ffi::c_int;

pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut Mul: ::core::ffi::c_int = 0;
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut PAO_Lmax1: ::core::ffi::c_int = 0;
    let mut PAO_Mul1: ::core::ffi::c_int = 0;
    let mut Mesh1: ::core::ffi::c_int = 0;
    let mut PAO_Lmax2: ::core::ffi::c_int = 0;
    let mut PAO_Mul2: ::core::ffi::c_int = 0;
    let mut Mesh2: ::core::ffi::c_int = 0;
    let mut exflag: [::core::ffi::c_int; 20] = [0; 20];
    let mut PAO1: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut PAO2: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    let mut XV: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut RV: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut dum: ::core::ffi::c_double = 0.;
    let mut buf: [::core::ffi::c_char; 1000] = [0; 1000];
    let mut file1: [::core::ffi::c_char; 200] = [0; 200];
    let mut file2: [::core::ffi::c_char; 200] = [0; 200];
    let mut file3: [::core::ffi::c_char; 200] = [0; 200];
    let mut st: [::core::ffi::c_char; 3000] = [0; 3000];
    let mut st1: [::core::ffi::c_char; 3000] = [0; 3000];
    if argc != 4 as ::core::ffi::c_int {
        'port_c_scope_5681: {
            printf(b"Usage:\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"  ./expao In1.pao In2.pao Out.pao\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_open(*argv.offset(1 as ::core::ffi::c_int as isize));
    input_int(
        b"PAO.Lmax\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut PAO_Lmax1,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"PAO.Mul\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut PAO_Mul1,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"grid.num.output\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Mesh1,
        0 as ::core::ffi::c_int,
    );
    PAO1 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((PAO_Lmax1 + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_4442: {
        i = 0 as ::core::ffi::c_int;
        while i < PAO_Lmax1 + 1 as ::core::ffi::c_int {
            'port_c_scope_5572: {
                let fresh0 = &raw mut *PAO1.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(PAO_Mul1 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_5574: {
                    j = 0 as ::core::ffi::c_int;
                    while j < PAO_Mul1 {
                        'port_c_scope_5578: {
                            let fresh1 = &raw mut *(*PAO1.offset(i as isize)).offset(j as isize);
                            *fresh1 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Mesh1 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    XV = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Mesh1 as size_t),
    ) as *mut ::core::ffi::c_double;
    RV = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(Mesh1 as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_4445: {
        L = 0 as ::core::ffi::c_int;
        while L <= PAO_Lmax1 {
            'port_c_scope_5386: {
                sprintf(
                    &raw mut file1 as *mut ::core::ffi::c_char,
                    b"<pseudo.atomic.orbitals.L=%i\0" as *const u8 as *const ::core::ffi::c_char,
                    L,
                );
                sprintf(
                    &raw mut file2 as *mut ::core::ffi::c_char,
                    b"pseudo.atomic.orbitals.L=%i>\0" as *const u8 as *const ::core::ffi::c_char,
                    L,
                );
                CGlobals::fp = input_find(&raw mut file1 as *mut ::core::ffi::c_char);
                if !CGlobals::fp.is_null() {
                    'port_c_scope_5413: {
                        'port_c_scope_5414: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Mesh1 {
                                'port_c_scope_5418: {
                                    'port_c_scope_5419: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= PAO_Mul1 + 1 as ::core::ffi::c_int {
                                            'port_c_scope_5423: {
                                                if fscanf(
                                                    CGlobals::fp,
                                                    b"%lf\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut dum,
                                                ) == EOF
                                                {
                                                    'port_c_scope_5426: {
                                                        printf(
                                                            b"File error in pseudo.atomic.orbitals.L=%i\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            L,
                                                        );
                                                    }
                                                } else {
                                                    'port_c_scope_5427: {
                                                        if j == 0 as ::core::ffi::c_int {
                                                            *XV.offset(i as isize) = dum;
                                                        } else if j == 1 as ::core::ffi::c_int {
                                                            *RV.offset(i as isize) = dum;
                                                        } else {
                                                            *(*(*PAO1.offset(L as isize))
                                                                .offset(
                                                                    (j - 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .offset(i as isize) = dum;
                                                        }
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
                if input_last(&raw mut file2 as *mut ::core::ffi::c_char) == 0 {
                    'port_c_scope_5392: {
                        printf(
                            b"Format error in pseudo.atomic.orbitals.L=%i\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            L,
                        );
                        exit(1 as ::core::ffi::c_int);
                    }
                }
            }
            L += 1;
        }
    }
    input_close();
    input_open(*argv.offset(2 as ::core::ffi::c_int as isize));
    input_int(
        b"PAO.Lmax\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut PAO_Lmax2,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"PAO.Mul\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut PAO_Mul2,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"grid.num.output\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut Mesh2,
        0 as ::core::ffi::c_int,
    );
    if PAO_Lmax1 != PAO_Lmax2 {
        'port_c_scope_5329: {
            printf(b"PAO.Lmax1 is inconsistent.\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    }
    if PAO_Mul1 != PAO_Mul2 {
        'port_c_scope_5312: {
            printf(b"PAO.Mul1 is inconsistent.\n\0" as *const u8 as *const ::core::ffi::c_char);
            exit(0 as ::core::ffi::c_int);
        }
    }
    if Mesh1 != Mesh2 {
        'port_c_scope_5295: {
            printf(
                b"grid.num.output is inconsistent.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    PAO2 = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((PAO_Lmax2 + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_4455: {
        i = 0 as ::core::ffi::c_int;
        while i < PAO_Lmax2 + 1 as ::core::ffi::c_int {
            'port_c_scope_5218: {
                let fresh2 = &raw mut *PAO2.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(PAO_Mul2 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_5220: {
                    j = 0 as ::core::ffi::c_int;
                    while j < PAO_Mul2 {
                        'port_c_scope_5224: {
                            let fresh3 = &raw mut *(*PAO2.offset(i as isize)).offset(j as isize);
                            *fresh3 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Mesh2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_4456: {
        L = 0 as ::core::ffi::c_int;
        while L <= PAO_Lmax2 {
            'port_c_scope_5043: {
                sprintf(
                    &raw mut file1 as *mut ::core::ffi::c_char,
                    b"<pseudo.atomic.orbitals.L=%i\0" as *const u8 as *const ::core::ffi::c_char,
                    L,
                );
                sprintf(
                    &raw mut file2 as *mut ::core::ffi::c_char,
                    b"pseudo.atomic.orbitals.L=%i>\0" as *const u8 as *const ::core::ffi::c_char,
                    L,
                );
                CGlobals::fp = input_find(&raw mut file1 as *mut ::core::ffi::c_char);
                if !CGlobals::fp.is_null() {
                    'port_c_scope_5073: {
                        'port_c_scope_5074: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Mesh2 {
                                'port_c_scope_5078: {
                                    'port_c_scope_5079: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= PAO_Mul2 + 1 as ::core::ffi::c_int {
                                            'port_c_scope_5083: {
                                                if fscanf(
                                                    CGlobals::fp,
                                                    b"%lf\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut dum,
                                                ) == EOF
                                                {
                                                    'port_c_scope_5086: {
                                                        printf(
                                                            b"File error in pseudo.atomic.orbitals.L=%i\n\0"
                                                                as *const u8 as *const ::core::ffi::c_char,
                                                            L,
                                                        );
                                                    }
                                                } else {
                                                    'port_c_scope_5087: {
                                                        if j == 0 as ::core::ffi::c_int {
                                                            *XV.offset(i as isize) = dum;
                                                        } else if j == 1 as ::core::ffi::c_int {
                                                            *RV.offset(i as isize) = dum;
                                                        } else {
                                                            *(*(*PAO2.offset(L as isize))
                                                                .offset(
                                                                    (j - 2 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                            .offset(i as isize) = dum;
                                                        }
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
                if input_last(&raw mut file2 as *mut ::core::ffi::c_char) == 0 {
                    'port_c_scope_5049: {
                        printf(
                            b"Format error in pseudo.atomic.orbitals.L=%i\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            L,
                        );
                        exit(1 as ::core::ffi::c_int);
                    }
                }
            }
            L += 1;
        }
    }
    input_close();
    printf(
        b"%s %s %s %s\n\0" as *const u8 as *const ::core::ffi::c_char,
        *argv.offset(0 as ::core::ffi::c_int as isize),
        *argv.offset(1 as ::core::ffi::c_int as isize),
        *argv.offset(2 as ::core::ffi::c_int as isize),
        *argv.offset(3 as ::core::ffi::c_int as isize),
    );
    'port_c_scope_4459: {
        L = 0 as ::core::ffi::c_int;
        while L <= PAO_Lmax1 {
            'port_c_scope_4915: {
                printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                printf(
                    b"How many PAOs do you employ from %s with L=%2d (Max:%2d) :    \0" as *const u8
                        as *const ::core::ffi::c_char,
                    *argv.offset(2 as ::core::ffi::c_int as isize),
                    L,
                    PAO_Mul1,
                );
                fgets(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    1000 as ::core::ffi::c_int,
                    CGlobals::stdin,
                );
                sscanf(
                    &raw mut buf as *mut ::core::ffi::c_char,
                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                    (&raw mut exflag as *mut ::core::ffi::c_int).offset(L as isize)
                        as *mut ::core::ffi::c_int,
                );
                printf(
                    b"which means that PAOs with L=%2d consist of %s (0 to %2d) and %s (0 to %2d)\n\0"
                        as *const u8 as *const ::core::ffi::c_char,
                    L,
                    *argv.offset(1 as ::core::ffi::c_int as isize),
                    PAO_Mul1 - exflag[L as usize] - 1 as ::core::ffi::c_int,
                    *argv.offset(2 as ::core::ffi::c_int as isize),
                    exflag[L as usize] - 1 as ::core::ffi::c_int,
                );
            }
            L += 1;
        }
    }
    fp1 = fopen(
        *argv.offset(3 as ::core::ffi::c_int as isize),
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    fseek(fp1, 0 as ::core::ffi::c_long, SEEK_END);
    fp2 = fopen(
        *argv.offset(1 as ::core::ffi::c_int as isize),
        b"r\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if fp2 != NULL.cast::<FILE>() {
        'port_c_scope_4623: {
            'port_atomic_main_11: while fgets(
                &raw mut st as *mut ::core::ffi::c_char,
                800 as ::core::ffi::c_int,
                fp2,
            ) != NULL.cast::<::core::ffi::c_char>()
            {
                'port_c_scope_4634: {
                    string_tolower(
                        &raw mut st as *mut ::core::ffi::c_char,
                        &raw mut st1 as *mut ::core::ffi::c_char,
                    );
                    if strncmp(
                        &raw mut st1 as *mut ::core::ffi::c_char,
                        b"pao.lmax\0" as *const u8 as *const ::core::ffi::c_char,
                        8 as size_t,
                    ) == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_4638: {
                            fprintf(
                                fp1,
                                b"PAO.Lmax   %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                PAO_Lmax1,
                            );
                            fprintf(
                                fp1,
                                b"PAO.Mul    %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                PAO_Mul1,
                            );
                            'port_c_scope_4655: {
                                L = 0 as ::core::ffi::c_int;
                                while L <= PAO_Lmax1 {
                                    'port_c_scope_4660: {
                                        fprintf(
                                            fp1,
                                            b"<pseudo.atomic.orbitals.L=%d\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            L,
                                        );
                                        'port_c_scope_4662: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < Mesh1 {
                                                'port_c_scope_4677: {
                                                    fprintf(
                                                        fp1,
                                                        b"%18.15f %18.15f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *XV.offset(i as isize),
                                                        *RV.offset(i as isize),
                                                    );
                                                    'port_c_scope_4679: {
                                                        Mul = 0 as ::core::ffi::c_int;
                                                        while Mul < PAO_Mul1 - exflag[L as usize] {
                                                            'port_c_scope_4734: {
                                                                fprintf(
                                                            fp1,
                                                            b"%18.15f \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*PAO1.offset(L as isize))
                                                                .offset(Mul as isize))
                                                            .offset(i as isize),
                                                        );
                                                            }
                                                            Mul += 1;
                                                        }
                                                    }
                                                    'port_c_scope_4680: {
                                                        Mul = 0 as ::core::ffi::c_int;
                                                        while Mul < exflag[L as usize] {
                                                            'port_c_scope_4692: {
                                                                fprintf(
                                                            fp1,
                                                            b"%18.15f \0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            *(*(*PAO2.offset(L as isize))
                                                                .offset(Mul as isize))
                                                            .offset(i as isize),
                                                        );
                                                            }
                                                            Mul += 1;
                                                        }
                                                    }
                                                    fprintf(
                                                        fp1,
                                                        b"\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        fprintf(
                                            fp1,
                                            b"pseudo.atomic.orbitals.L=%d>\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            L,
                                        );
                                    }
                                    L += 1;
                                }
                            }
                            break 'port_atomic_main_11;
                        }
                    } else {
                        'port_c_scope_4639: {
                            fprintf(
                                fp1,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut st as *mut ::core::ffi::c_char,
                            );
                        }
                    }
                }
            }
            fclose(fp2);
        }
    }
    fclose(fp1);
    'port_c_scope_4465: {
        i = 0 as ::core::ffi::c_int;
        while i < PAO_Lmax1 + 1 as ::core::ffi::c_int {
            'port_c_scope_4563: {
                'port_c_scope_4564: {
                    j = 0 as ::core::ffi::c_int;
                    while j < PAO_Mul1 {
                        'port_c_scope_4579: {
                            free(*(*PAO1.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*PAO1.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(PAO1 as *mut ::core::ffi::c_void);
    'port_c_scope_4467: {
        i = 0 as ::core::ffi::c_int;
        while i < PAO_Lmax2 + 1 as ::core::ffi::c_int {
            'port_c_scope_4498: {
                'port_c_scope_4499: {
                    j = 0 as ::core::ffi::c_int;
                    while j < PAO_Mul2 {
                        'port_c_scope_4515: {
                            free(*(*PAO2.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*PAO2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(PAO2 as *mut ::core::ffi::c_void);
    free(XV as *mut ::core::ffi::c_void);
    free(RV as *mut ::core::ffi::c_void);
    return 0;
}
pub unsafe extern "C" fn string_tolower(
    mut buf: *mut ::core::ffi::c_char,
    mut buf1: *mut ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut c: *mut ::core::ffi::c_char = buf;
    let mut c1: *mut ::core::ffi::c_char = buf1;
    while *c != 0 {
        'port_c_scope_2062: {
            *c1 = tolower(*c as ::core::ffi::c_int) as ::core::ffi::c_char;
            c = c.offset(1);
            c1 = c1.offset(1);
        }
    }
    return buf;
}
pub unsafe extern "C" fn input_open(mut fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    CGlobals::nestlevel += 1;
    if CGlobals::nestlevel >= MAXNEST {
        'port_c_scope_2148: {
            printf(
                b"input_open: can not open a further file. nestlevel=%d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::nestlevel,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    CGlobals::fpnest[CGlobals::nestlevel as usize] =
        fopen(fname, b"r\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    CGlobals::fp = CGlobals::fpnest[CGlobals::nestlevel as usize];
    CGlobals::errorlevel = 0 as ::core::ffi::c_int;
    if CGlobals::fp == NULL.cast::<FILE>() {
        'port_c_scope_2107: {
            printf(
                b"input_open: can not open %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                fname,
            );
            return 0 as ::core::ffi::c_int;
        }
    }
    return 1 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn input_close() -> ::core::ffi::c_int {
    let mut ret: ::core::ffi::c_int = 0;
    ret = fclose(CGlobals::fp);
    CGlobals::fp = NULL.cast::<FILE>();
    CGlobals::nestlevel -= 1;
    if CGlobals::nestlevel >= 0 as ::core::ffi::c_int {
        CGlobals::fp = CGlobals::fpnest[CGlobals::nestlevel as usize];
    }
    return ret;
}
unsafe extern "C" fn strlen_trim(mut str: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut len: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    len = strlen(str) as ::core::ffi::c_int;
    'port_c_scope_2359: {
        i = len - 1 as ::core::ffi::c_int;
        while i >= 0 as ::core::ffi::c_int {
            'port_c_scope_2365: {
                if *str.offset(i as isize) as ::core::ffi::c_int != ' ' as i32
                    || *str.offset(i as isize) as ::core::ffi::c_int != '\t' as i32
                {
                    return i + 1 as ::core::ffi::c_int;
                }
            }
            i += 1;
        }
    }
    return 0 as ::core::ffi::c_int;
}
unsafe extern "C" fn string_toupper(mut buf: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut c: *mut ::core::ffi::c_char = buf;
    while *c != 0 {
        'port_c_scope_3663: {
            *c = toupper(*c as ::core::ffi::c_int) as ::core::ffi::c_char;
            c = c.offset(1);
        }
    }
    return buf;
}
pub unsafe extern "C" fn mystrcasestr(
    mut str1: *mut ::core::ffi::c_char,
    mut str2: *const ::core::ffi::c_char,
) -> *mut ::core::ffi::c_char {
    let mut s1: [::core::ffi::c_char; 500] = [0; 500];
    let mut s2: [::core::ffi::c_char; 500] = [0; 500];
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    strcpy(&raw mut s1 as *mut ::core::ffi::c_char, str1);
    strcpy(&raw mut s2 as *mut ::core::ffi::c_char, str2);
    string_toupper(&raw mut s1 as *mut ::core::ffi::c_char);
    string_toupper(&raw mut s2 as *mut ::core::ffi::c_char);
    c = strstr(
        &raw mut s1 as *mut ::core::ffi::c_char,
        &raw mut s2 as *mut ::core::ffi::c_char,
    );
    if c == NULL.cast::<::core::ffi::c_char>() {
        'port_c_scope_3611: {
            return NULL.cast::<::core::ffi::c_char>();
        }
    } else {
        'port_c_scope_3612: {
            return str1.offset(c.offset_from(&raw mut s1 as *mut ::core::ffi::c_char)
                as ::core::ffi::c_long as isize) as *mut ::core::ffi::c_char;
        }
    };
}
unsafe extern "C" fn nexttoken(mut c: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    while *c as ::core::ffi::c_int == ' ' as i32 || *c as ::core::ffi::c_int == '\t' as i32 {
        c = c.offset(1);
    }
    return c;
}
pub unsafe extern "C" fn input_cmpstring(
    mut str: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    mut nvals: ::core::ffi::c_int,
    mut strval: *mut *mut ::core::ffi::c_char,
    mut ivals: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut lenstr: ::core::ffi::c_int = 0;
    let mut lenstrval: ::core::ffi::c_int = 0;
    lenstr = strlen_trim(str);
    'port_c_scope_2219: {
        i = 0 as ::core::ffi::c_int;
        while i < nvals {
            'port_c_scope_2225: {
                lenstrval = strlen_trim(*strval.offset(i as isize));
                if CGlobals::printlevel > 10 as ::core::ffi::c_int {
                    'port_c_scope_2317: {
                        printf(
                            b"%d %d %s %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            lenstr,
                            lenstrval,
                            str,
                            *strval.offset(i as isize),
                        );
                    }
                }
                if lenstr == lenstrval
                    && strncasecmp(str, *strval.offset(i as isize), lenstr as size_t)
                        == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_2230: {
                        if CGlobals::printlevel > 10 as ::core::ffi::c_int {
                            'port_c_scope_2274: {
                                printf(
                                    b"<%s> found\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    *strval.offset(i as isize),
                                );
                            }
                        }
                        *ret = *ivals.offset(i as isize);
                        if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                            'port_c_scope_2237: {
                                printf(
                                    b"%s=%s %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                    str,
                                    *strval.offset(i as isize),
                                    *ivals.offset(i as isize),
                                );
                            }
                        }
                        return 1 as ::core::ffi::c_int;
                    }
                }
            }
            i += 1;
        }
    }
    return 0 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn input_errorCount() -> ::core::ffi::c_int {
    return CGlobals::errorlevel;
}
pub const SIZE_LOGICAL_DEFAULT: ::core::ffi::c_int = 10 as ::core::ffi::c_int;
pub const BUFSIZE: ::core::ffi::c_int = 200 as ::core::ffi::c_int;
pub unsafe extern "C" fn input_logical(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    defval: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut strval: [*mut ::core::ffi::c_char; SIZE_LOGICAL_DEFAULT as usize] = [
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"yes\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"true\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b".true.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ok\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"no\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"false\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b".false.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"ng\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    let mut ival: [::core::ffi::c_int; SIZE_LOGICAL_DEFAULT as usize] = [
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        1 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    ];
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = defval;
    rewind(CGlobals::fp);
    'port_atomic_input_logical_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 10048703153582371463;
            break 'port_atomic_input_logical_0;
        }
        'port_c_scope_2463: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_logical_0;
            }
            'port_c_scope_2468: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_2569: {
                        current_block = 6095836867031589604;
                        break 'port_atomic_input_logical_0;
                    }
                }
                if !(input_cmpstring(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    ret,
                    SIZE_LOGICAL_DEFAULT,
                    &raw mut strval as *mut *mut ::core::ffi::c_char,
                    &raw mut ival as *mut ::core::ffi::c_int,
                ) != 0)
                {
                    'port_c_scope_2473: {
                        current_block = 6095836867031589604;
                        break 'port_atomic_input_logical_0;
                    }
                }
                'port_c_scope_2472: {
                    if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                        'port_c_scope_2479: {
                            printf(
                                b"%s=%s=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                                key,
                                &raw mut val_inbuf as *mut ::core::ffi::c_char,
                                *ret,
                            );
                        }
                    }
                    return 1 as ::core::ffi::c_int;
                }
            }
        }
    }
    match current_block {
        10048703153582371463 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR, key=%s value=logical\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_int(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    defval: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = defval;
    rewind(CGlobals::fp);
    'port_atomic_input_int_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 12800627514080957624;
            break 'port_atomic_input_int_0;
        }
        'port_c_scope_2686: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_int_0;
            }
            'port_c_scope_2691: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_2737: {
                        current_block = 4450844577611788323;
                        break 'port_atomic_input_int_0;
                    }
                }
                nread = sscanf(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                    ret,
                );
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_2706: {
                        printf(
                            b"%s= %d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            *ret,
                        );
                    }
                }
                if nread != 1 as ::core::ffi::c_int {
                    'port_c_scope_2699: {
                        current_block = 4450844577611788323;
                        break 'port_atomic_input_int_0;
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        12800627514080957624 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR, key=%s value=int\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_double(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_double,
    defval: ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = defval;
    rewind(CGlobals::fp);
    'port_atomic_input_double_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 12800627514080957624;
            break 'port_atomic_input_double_0;
        }
        'port_c_scope_2848: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_double_0;
            }
            'port_c_scope_2853: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_2899: {
                        current_block = 16106776727860715413;
                        break 'port_atomic_input_double_0;
                    }
                }
                nread = sscanf(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                    ret,
                );
                if nread != 1 as ::core::ffi::c_int {
                    'port_c_scope_2878: {
                        current_block = 16106776727860715413;
                        break 'port_atomic_input_double_0;
                    }
                }
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_2861: {
                        printf(
                            b"%s= %E\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            *ret,
                        );
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        12800627514080957624 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR, key=%s value=double\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return 0 as ::core::ffi::c_int;
        }
    };
}
pub unsafe extern "C" fn input_string(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_char,
    mut defval: *const ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    strcpy(ret, defval);
    rewind(CGlobals::fp);
    'port_atomic_input_string_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 7651349459974463963;
            break 'port_atomic_input_string_0;
        }
        'port_c_scope_3011: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_string_0;
            }
            'port_c_scope_3016: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_3049: {
                        current_block = 9207136143260476705;
                        break 'port_atomic_input_string_0;
                    }
                }
                strcpy(ret, &raw mut val_inbuf as *mut ::core::ffi::c_char);
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_3023: {
                        printf(
                            b"%s=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            ret,
                        );
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        7651349459974463963 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value=string\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_string2int(
    mut key: *const ::core::ffi::c_char,
    mut ret: *mut ::core::ffi::c_int,
    mut nvals: ::core::ffi::c_int,
    mut strval: *mut *mut ::core::ffi::c_char,
    mut ivals: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut iret: ::core::ffi::c_int = 0;
    let mut nread: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut val_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    keylen = strlen_trim(key);
    *ret = *ivals.offset(0 as ::core::ffi::c_int as isize);
    rewind(CGlobals::fp);
    'port_atomic_input_string2int_0: loop {
        if fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
            current_block = 12800627514080957624;
            break 'port_atomic_input_string2int_0;
        }
        'port_c_scope_4274: {
            nread = sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s %s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
                &raw mut val_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 'port_atomic_input_string2int_0;
            }
            'port_c_scope_4279: {
                if nread != 2 as ::core::ffi::c_int {
                    'port_c_scope_4330: {
                        current_block = 2361990064400869626;
                        break 'port_atomic_input_string2int_0;
                    }
                }
                iret = input_cmpstring(
                    &raw mut val_inbuf as *mut ::core::ffi::c_char,
                    ret,
                    nvals,
                    strval,
                    ivals,
                );
                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_4295: {
                        printf(
                            b"%s=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                            key,
                            *ret,
                        );
                    }
                }
                if iret == 0 as ::core::ffi::c_int {
                    'port_c_scope_4289: {
                        current_block = 2361990064400869626;
                        break 'port_atomic_input_string2int_0;
                    }
                }
                return iret;
            }
        }
    }
    match current_block {
        12800627514080957624 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_stringv(
    mut key: *const ::core::ffi::c_char,
    nret: ::core::ffi::c_int,
    mut ret: *mut *mut ::core::ffi::c_char,
    mut defval: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut i: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    'port_c_scope_3144: {
        i = 0 as ::core::ffi::c_int;
        while i < nret {
            'port_c_scope_3384: {
                strcpy(*ret.offset(i as isize), *defval.offset(i as isize));
            }
            i += 1;
        }
    }
    rewind(CGlobals::fp);
    's_35: loop {
        c = fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
        if c.is_null() {
            current_block = 11307063007268554308;
            break 's_35;
        }
        'port_c_scope_3168: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 's_35;
            }
            'port_c_scope_3173: {
                c = strstr(&raw mut buf as *mut ::core::ffi::c_char, key)
                    .offset(keylen as isize)
                    .offset(1 as ::core::ffi::c_int as isize);

                'port_c_scope_3175: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nret {
                        'port_c_scope_3227: {
                            c = nexttoken(c);
                            if sscanf(
                                c,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                *ret.offset(i as isize),
                            ) != 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_3248: {
                                    current_block = 13142220560113660265;
                                    break 's_35;
                                }
                            }
                            c = c.offset(strlen(*ret.offset(i as isize)) as isize);
                        }
                        i += 1;
                    }
                }

                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_3180: {
                        printf(b"%s= \0" as *const u8 as *const ::core::ffi::c_char, key);
                        'port_c_scope_3182: {
                            i = 0 as ::core::ffi::c_int;
                            while i < nret {
                                'port_c_scope_3192: {
                                    printf(
                                        b"%s|\0" as *const u8 as *const ::core::ffi::c_char,
                                        *ret.offset(i as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        11307063007268554308 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value= %d strings\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                key,
                nret,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_doublev(
    mut key: *const ::core::ffi::c_char,
    nret: ::core::ffi::c_int,
    mut ret: *mut ::core::ffi::c_double,
    mut defval: *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut i: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    'port_c_scope_3431: {
        i = 0 as ::core::ffi::c_int;
        while i < nret {
            'port_c_scope_3768: {
                *ret.offset(i as isize) = *defval.offset(i as isize);
            }
            i += 1;
        }
    }
    rewind(CGlobals::fp);
    's_35: loop {
        c = fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
        if c.is_null() {
            current_block = 17478428563724192186;
            break 's_35;
        }
        'port_c_scope_3454: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 's_35;
            }
            'port_c_scope_3459: {
                c = mystrcasestr(&raw mut buf as *mut ::core::ffi::c_char, key);
                c = c.offset((keylen + 1 as ::core::ffi::c_int) as isize)
                    as *mut ::core::ffi::c_char;

                'port_c_scope_3462: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nret {
                        'port_c_scope_3514: {
                            c = nexttoken(c);
                            if sscanf(
                                c,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 3745704554056371585;
                                break 's_35;
                            }
                            if sscanf(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                ret.offset(i as isize) as *mut ::core::ffi::c_double,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 3745704554056371585;
                                break 's_35;
                            }
                            c = c.offset(strlen(&raw mut buf as *mut ::core::ffi::c_char) as isize);
                        }
                        i += 1;
                    }
                }

                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_3467: {
                        printf(b"%s= \0" as *const u8 as *const ::core::ffi::c_char, key);
                        'port_c_scope_3469: {
                            i = 0 as ::core::ffi::c_int;
                            while i < nret {
                                'port_c_scope_3479: {
                                    printf(
                                        b"%lf|\0" as *const u8 as *const ::core::ffi::c_char,
                                        *ret.offset(i as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        17478428563724192186 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value= %d doubles\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                key,
                nret,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_intv(
    mut key: *const ::core::ffi::c_char,
    mut nret: ::core::ffi::c_int,
    mut ret: *mut ::core::ffi::c_int,
    mut defval: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut current_block: u64;
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut c: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut i: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    'port_c_scope_3811: {
        i = 0 as ::core::ffi::c_int;
        while i < nret {
            'port_c_scope_4031: {
                *ret.offset(i as isize) = *defval.offset(i as isize);
            }
            i += 1;
        }
    }
    rewind(CGlobals::fp);
    's_35: loop {
        c = fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
        if c.is_null() {
            current_block = 11194104282611034094;
            break 's_35;
        }
        'port_c_scope_3834: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if !(keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int)
            {
                continue 's_35;
            }
            'port_c_scope_3839: {
                c = mystrcasestr(&raw mut buf as *mut ::core::ffi::c_char, key)
                    .offset(keylen as isize)
                    .offset(1 as ::core::ffi::c_int as isize);

                'port_c_scope_3841: {
                    i = 0 as ::core::ffi::c_int;
                    while i < nret {
                        'port_c_scope_3893: {
                            c = nexttoken(c);
                            if sscanf(
                                c,
                                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                &raw mut buf as *mut ::core::ffi::c_char,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 1830683543840351903;
                                break 's_35;
                            }
                            if sscanf(
                                &raw mut buf as *mut ::core::ffi::c_char,
                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                ret.offset(i as isize) as *mut ::core::ffi::c_int,
                            ) != 1 as ::core::ffi::c_int
                            {
                                current_block = 1830683543840351903;
                                break 's_35;
                            }
                            c = c.offset(strlen(&raw mut buf as *mut ::core::ffi::c_char) as isize);
                        }
                        i += 1;
                    }
                }

                if CGlobals::printlevel > 0 as ::core::ffi::c_int {
                    'port_c_scope_3846: {
                        printf(b"%s=\0" as *const u8 as *const ::core::ffi::c_char, key);
                        'port_c_scope_3848: {
                            i = 1 as ::core::ffi::c_int;
                            while i < nret {
                                'port_c_scope_3858: {
                                    printf(
                                        b"%d|\0" as *const u8 as *const ::core::ffi::c_char,
                                        *ret.offset(i as isize),
                                    );
                                }
                                i += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                }
                return 1 as ::core::ffi::c_int;
            }
        }
    }
    match current_block {
        11194104282611034094 => return 0 as ::core::ffi::c_int,
        _ => {
            printf(
                b"\nERROR key=%s value= %d intv\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
                nret,
            );
            CGlobals::errorlevel += 1;
            return -(1 as ::core::ffi::c_int);
        }
    };
}
pub unsafe extern "C" fn input_find(mut key: *const ::core::ffi::c_char) -> *mut FILE {
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    rewind(CGlobals::fp);
    while !fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp).is_null() {
        'port_c_scope_4078: {
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut key_inbuf as *mut ::core::ffi::c_char,
            );
            buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
            if keylen == buflen
                && strncasecmp(
                    key,
                    &raw mut key_inbuf as *mut ::core::ffi::c_char,
                    keylen as size_t,
                ) == 0 as ::core::ffi::c_int
            {
                'port_c_scope_4083: {
                    return CGlobals::fp;
                }
            }
        }
    }
    return NULL.cast::<FILE>();
}
pub unsafe extern "C" fn input_last(mut key: *const ::core::ffi::c_char) -> ::core::ffi::c_int {
    let size: ::core::ffi::c_int = BUFSIZE;
    let mut buf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut key_inbuf: [::core::ffi::c_char; BUFSIZE as usize] = ::core::mem::transmute::<
        [u8; BUFSIZE as usize],
        [::core::ffi::c_char; BUFSIZE as usize],
    >(
        *b"\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut keylen: ::core::ffi::c_int = 0;
    let mut buflen: ::core::ffi::c_int = 0;
    keylen = strlen_trim(key);
    fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
    fgets(&raw mut buf as *mut ::core::ffi::c_char, size, CGlobals::fp);
    sscanf(
        &raw mut buf as *mut ::core::ffi::c_char,
        b"%s\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut key_inbuf as *mut ::core::ffi::c_char,
    );
    buflen = strlen_trim(&raw mut key_inbuf as *mut ::core::ffi::c_char);
    if keylen == buflen
        && strncasecmp(
            key,
            &raw mut key_inbuf as *mut ::core::ffi::c_char,
            keylen as size_t,
        ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_4168: {
            return 1 as ::core::ffi::c_int;
        }
    }
    return 0 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stdin: *mut FILE;
    }
    pub(super) static mut fp: *mut FILE = super::NULL.cast::<FILE>();
    pub(super) static mut nestlevel: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    pub(super) static mut fpnest: [*mut FILE; super::MAXNEST as usize] =
        [::core::ptr::null::<FILE>() as *mut FILE; super::MAXNEST as usize];
    pub(super) static mut printlevel: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pub(super) static mut errorlevel: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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

pub const fp_bsize: ::core::ffi::c_int = 1048576;
