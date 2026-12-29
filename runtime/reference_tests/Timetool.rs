// Original source: source/Timetool.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn times(__buffer: *mut tms) -> clock_t;
    fn strcat(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strdup(__s: *const ::core::ffi::c_char) -> *mut ::core::ffi::c_char;
    fn strlen(__s: *const ::core::ffi::c_char) -> size_t;
    fn strcasecmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __clock_t = ::core::ffi::c_long;
pub type clock_t = __clock_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tms {
    pub tms_utime: clock_t,
    pub tms_stime: clock_t,
    pub tms_cutime: clock_t,
    pub tms_cstime: clock_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _Tlist {
    pub name: *mut ::core::ffi::c_char,
    pub stime: ::core::ffi::c_float,
    pub etime: ::core::ffi::c_float,
    pub count: ::core::ffi::c_int,
    pub flag: ::core::ffi::c_int,
    pub next: *mut _Tlist,
    pub child: *mut _Tlist,
}
pub type Tlist = _Tlist;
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

pub const MAXSTACKLIST: ::core::ffi::c_int = 50 as ::core::ffi::c_int;

unsafe extern "C" fn fillspc(mut buf: *mut ::core::ffi::c_char, mut n: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut len: ::core::ffi::c_int = 0;
    len = strlen(buf) as ::core::ffi::c_int;
    if len > n {
        'port_c_scope_3604: {
            *buf.offset(n as isize) = '\0' as i32 as ::core::ffi::c_char;
            return;
        }
    }
    'port_c_scope_3569: {
        i = len;
        while i < n {
            'port_c_scope_3582: {
                *buf.offset(i as isize) = ' ' as i32 as ::core::ffi::c_char;
            }
            i += 1;
        }
    }
    *buf.offset(n as isize) = '\0' as i32 as ::core::ffi::c_char;
}
unsafe extern "C" fn Timetool_printlist(
    mut level: ::core::ffi::c_int,
    mut top: *mut Tlist,
    mut grandtotal: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut now: *mut Tlist = ::core::ptr::null_mut::<Tlist>();
    let mut tab: *mut ::core::ffi::c_char =
        b"  \0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut key: *mut ::core::ffi::c_char =
        b"<TIME>\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    let mut nbuf: ::core::ffi::c_int = 60 as ::core::ffi::c_int;
    let mut buf: [::core::ffi::c_char; 200] = [0; 200];
    let mut total: ::core::ffi::c_double = 0.;
    let mut subtotal: ::core::ffi::c_double = 0.;
    let mut t0: ::core::ffi::c_double = 0.;
    total = 0.0f64;
    'port_c_scope_3644: {
        now = top;
        while !now.is_null() {
            'port_c_scope_4022: {
                total += (*now).etime as ::core::ffi::c_double;
            }
            now = (*now).next as *mut Tlist;
        }
    }
    if level == 0 as ::core::ffi::c_int {
        'port_c_scope_3981: {
            grandtotal = total;
            printf(
                b"------------------------  Summay of elapsed times ----------------------\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"%s %-30s %-8s %-8s %10s  %6s  %6s\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
                b"name\0" as *const u8 as *const ::core::ffi::c_char,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                b"#_called\0" as *const u8 as *const ::core::ffi::c_char,
                b"sec\0" as *const u8 as *const ::core::ffi::c_char,
                b"(%)\0" as *const u8 as *const ::core::ffi::c_char,
                b"%_per_call\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_3646: {
        now = top;
        while !now.is_null() {
            'port_c_scope_3693: {
                subtotal = 0.0f64;
                if !(*now).child.is_null() {
                    'port_c_scope_3697: {
                        subtotal = Timetool_printlist(
                            level + 1 as ::core::ffi::c_int,
                            (*now).child as *mut Tlist,
                            grandtotal,
                        );
                        printf(b"%s\0" as *const u8 as *const ::core::ffi::c_char, key);
                        *(&raw mut buf as *mut ::core::ffi::c_char) =
                            '\0' as i32 as ::core::ffi::c_char;
                        'port_c_scope_3833: {
                            i = 0 as ::core::ffi::c_int;
                            while i < level {
                                'port_c_scope_3916: {
                                    strcat(&raw mut buf as *mut ::core::ffi::c_char, tab);
                                }
                                i += 1;
                            }
                        }
                        strcat(&raw mut buf as *mut ::core::ffi::c_char, (*now).name);
                        fillspc(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            30 as ::core::ffi::c_int,
                        );
                        t0 = (*now).etime as ::core::ffi::c_double - subtotal;
                        t0 = if t0 > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                            t0
                        } else {
                            0.0f64
                        };
                        printf(
                            b" %-30s %8s %8d %10.2f  %6.2f  %6.2f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            b"ex_child\0" as *const u8 as *const ::core::ffi::c_char,
                            (*now).count,
                            t0,
                            t0 * 100.0f64 / grandtotal,
                            t0 * 100.0f64 / grandtotal / (*now).count as ::core::ffi::c_double,
                        );
                    }
                } else {
                    'port_c_scope_3698: {
                        printf(b"%s\0" as *const u8 as *const ::core::ffi::c_char, key);
                        *(&raw mut buf as *mut ::core::ffi::c_char) =
                            '\0' as i32 as ::core::ffi::c_char;
                        'port_c_scope_3701: {
                            i = 0 as ::core::ffi::c_int;
                            while i < level {
                                'port_c_scope_3793: {
                                    strcat(&raw mut buf as *mut ::core::ffi::c_char, tab);
                                }
                                i += 1;
                            }
                        }
                        strcat(&raw mut buf as *mut ::core::ffi::c_char, (*now).name);
                        fillspc(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            30 as ::core::ffi::c_int,
                        );
                        t0 = (*now).etime as ::core::ffi::c_double - subtotal;
                        t0 = if t0 > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                            t0
                        } else {
                            0.0f64
                        };
                        printf(
                            b" %-30s %8s %8d %10.2f  %6.2f  %6.2f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            b"________\0" as *const u8 as *const ::core::ffi::c_char,
                            (*now).count,
                            t0,
                            t0 * 100.0f64 / grandtotal,
                            t0 * 100.0f64 / grandtotal / (*now).count as ::core::ffi::c_double,
                        );
                    }
                }
            }
            now = (*now).next as *mut Tlist;
        }
    }
    if level == 0 as ::core::ffi::c_int {
        'port_c_scope_3653: {
            printf(
                b"%s %-30s %-8s %-8s %10.2f  %-6.2f\n\0" as *const u8 as *const ::core::ffi::c_char,
                key,
                b"total\0" as *const u8 as *const ::core::ffi::c_char,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                b"\0" as *const u8 as *const ::core::ffi::c_char,
                total,
                100.0f64,
            );
            printf(
                b"------------------------------------------------------------------------\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    return total;
}
unsafe extern "C" fn Timetool_findname(
    mut top: *mut Tlist,
    mut name: *mut ::core::ffi::c_char,
) -> *mut Tlist {
    let mut now: *mut Tlist = ::core::ptr::null_mut::<Tlist>();
    let mut tmp: *mut Tlist = ::core::ptr::null_mut::<Tlist>();
    'port_c_scope_4052: {
        now = top;
        while !now.is_null() {
            'port_c_scope_4061: {
                if strcasecmp((*now).name, name) == 0 as ::core::ffi::c_int {
                    'port_c_scope_4090: {
                        return now;
                    }
                }
                if !(*now).child.is_null() {
                    'port_c_scope_4065: {
                        tmp = Timetool_findname((*now).child as *mut Tlist, name);
                        if !tmp.is_null() {
                            'port_c_scope_4068: {
                                return tmp;
                            }
                        }
                    }
                }
            }
            now = (*now).next as *mut Tlist;
        }
    }
    return NULL.cast::<Tlist>();
}
unsafe extern "C" fn Timetool_initlist(mut now: *mut Tlist) {
    (*now).name = NULL.cast::<::core::ffi::c_char>();
    (*now).stime = 0.0f32;
    (*now).etime = 0.0f32;
    (*now).count = 0 as ::core::ffi::c_int;
    (*now).flag = 0 as ::core::ffi::c_int;
    (*now).next = NULL.cast::<_Tlist>();
    (*now).child = NULL.cast::<_Tlist>();
}
#[no_mangle]
pub unsafe extern "C" fn Timetool_times(
    mut name: *mut ::core::ffi::c_char,
    mut flag: *mut ::core::ffi::c_char,
) {
    let mut ST: tms = tms {
        tms_utime: 0,
        tms_stime: 0,
        tms_cutime: 0,
        tms_cstime: 0,
    };
    if strcasecmp(flag, b"init\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
    {
        'port_c_scope_4653: {
            let mut i: ::core::ffi::c_int = 0;
            'port_c_scope_4655: {
                i = 0 as ::core::ffi::c_int;
                while i < MAXSTACKLIST {
                    'port_c_scope_4664: {
                        CGlobals::stacklist[i as usize] = NULL.cast::<Tlist>();
                    }
                    i += 1;
                }
            }
            CGlobals::stacklast = 0 as ::core::ffi::c_int;
            return;
        }
    }
    if strcasecmp(flag, b"print\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(flag, b"show\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
        || strcasecmp(flag, b"output\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_4611: {
            Timetool_printlist(0 as ::core::ffi::c_int, CGlobals::listtop, 0.0f64);
            return;
        }
    }
    if strcasecmp(flag, b"enter\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(flag, b"start\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_4306: {
            let mut now: *mut Tlist = ::core::ptr::null_mut::<Tlist>();
            let mut tmp: *mut Tlist = ::core::ptr::null_mut::<Tlist>();
            times(&raw mut ST);
            CGlobals::stacklast += 1;
            now = Timetool_findname(CGlobals::listtop, name);
            if !now.is_null() {
                'port_c_scope_4344: {
                    if CGlobals::Timetool_printlevel != 0 {
                        printf(
                            b"Timetool: name reenter %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            name,
                        );
                    }
                }
            } else {
                'port_c_scope_4345: {
                    now = CGlobals::stacklist
                        [(CGlobals::stacklast - 1 as ::core::ffi::c_int) as usize];
                    if !now.is_null() {
                        'port_c_scope_4349: {
                            if (*now).child == NULL.cast::<_Tlist>() {
                                'port_c_scope_4430: {
                                    if CGlobals::Timetool_printlevel != 0 {
                                        printf(
                                            b"%d name child %s\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::stacklast,
                                            name,
                                        );
                                    }
                                    (*now).child = malloc(::core::mem::size_of::<Tlist>() as size_t)
                                        as *mut Tlist
                                        as *mut _Tlist;
                                    now = (*now).child as *mut Tlist;
                                    Timetool_initlist(now);
                                    (*now).name = strdup(name);
                                    CGlobals::stacklist[CGlobals::stacklast as usize] = now;
                                }
                            } else {
                                'port_c_scope_4431: {
                                    if CGlobals::Timetool_printlevel != 0 {
                                        printf(
                                            b"Timetool: %d name next %s\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::stacklast,
                                            name,
                                        );
                                    }
                                    now = CGlobals::stacklist[CGlobals::stacklast as usize];
                                    (*now).next = malloc(::core::mem::size_of::<Tlist>() as size_t)
                                        as *mut Tlist
                                        as *mut _Tlist;
                                    now = (*now).next as *mut Tlist;
                                    Timetool_initlist(now);
                                    (*now).name = strdup(name);
                                    CGlobals::stacklist[CGlobals::stacklast as usize] = now;
                                }
                            }
                        }
                    } else {
                        'port_c_scope_4350: {
                            if CGlobals::Timetool_printlevel != 0 {
                                printf(
                                    b"Timetool: name next %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    name,
                                );
                            }
                            now = CGlobals::stacklist[CGlobals::stacklast as usize];
                            if !now.is_null() {
                                'port_c_scope_4383: {
                                    (*now).next = malloc(::core::mem::size_of::<Tlist>() as size_t)
                                        as *mut Tlist
                                        as *mut _Tlist;
                                    now = (*now).next as *mut Tlist;
                                }
                            } else {
                                'port_c_scope_4384: {
                                    now = malloc(::core::mem::size_of::<Tlist>() as size_t)
                                        as *mut Tlist;
                                    CGlobals::listtop = now;
                                }
                            }
                            Timetool_initlist(now);
                            (*now).name = strdup(name);
                            CGlobals::stacklist[CGlobals::stacklast as usize] = now;
                        }
                    }
                }
            }
            (*now).stime = (ST.tms_utime + ST.tms_stime) as ::core::ffi::c_float
                / CLOCKS_PER_SEC as ::core::ffi::c_float;
            (*now).count += 1;
            (*now).flag = 1 as ::core::ffi::c_int;
            return;
        }
    }
    if strcasecmp(flag, b"exit\0" as *const u8 as *const ::core::ffi::c_char)
        == 0 as ::core::ffi::c_int
        || strcasecmp(flag, b"end\0" as *const u8 as *const ::core::ffi::c_char)
            == 0 as ::core::ffi::c_int
    {
        'port_c_scope_4204: {
            let mut now: *mut Tlist = ::core::ptr::null_mut::<Tlist>();
            let mut tmp: *mut Tlist = ::core::ptr::null_mut::<Tlist>();
            times(&raw mut ST);
            if CGlobals::Timetool_printlevel != 0 {
                printf(
                    b"Timetool: %d name exit %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                    CGlobals::stacklast,
                    name,
                );
            }
            now = Timetool_findname(CGlobals::listtop, name);
            (*now).flag = 0 as ::core::ffi::c_int;
            (*now).etime += (ST.tms_utime + ST.tms_stime) as ::core::ffi::c_float
                / CLOCKS_PER_SEC as ::core::ffi::c_float
                - (*now).stime;
            CGlobals::stacklist[CGlobals::stacklast as usize] = now;
            CGlobals::stacklast -= 1;
            return;
        }
    }
    'port_c_scope_4185: {
        printf(
            b"Timetool: flag=%s undefined for name=%s\n\0" as *const u8
                as *const ::core::ffi::c_char,
            flag,
            name,
        );
        exit(100 as ::core::ffi::c_int);
    };
}
pub const CLOCKS_PER_SEC: __clock_t = 1000000 as ::core::ffi::c_int as __clock_t;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::Tlist;
    pub(super) static mut listtop: *mut Tlist = super::NULL.cast::<Tlist>();
    pub(super) static mut listlast: *mut Tlist = super::NULL.cast::<Tlist>();
    pub(super) static mut stacklist: [*mut Tlist; super::MAXSTACKLIST as usize] =
        [::core::ptr::null::<Tlist>() as *mut Tlist; super::MAXSTACKLIST as usize];
    pub(super) static mut stacklast: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    pub(super) static mut Timetool_printlevel: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
}
