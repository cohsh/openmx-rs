// Original source: source/jx_quicksort.c.
// /**********************************************************************
//   QuickSort.c:
//
//      QuickSort.c is a subroutine to quick-sort an array a with
//      an array b.
//
//   Log of QuickSort.c:
//
//      08/Dec/2005  Released by T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn qsort(
        __base: *mut ::core::ffi::c_void,
        __nmemb: size_t,
        __size: size_t,
        __compar: __compar_fn_t,
    );
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __compar_fn_t = Option<
    unsafe extern "C" fn(
        *const ::core::ffi::c_void,
        *const ::core::ffi::c_void,
    ) -> ::core::ffi::c_int,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ilists {
    pub a: ::core::ffi::c_int,
    pub b: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ilist3 {
    pub a: ::core::ffi::c_int,
    pub b: ::core::ffi::c_int,
    pub c: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dlists {
    pub a: ::core::ffi::c_double,
    pub b: ::core::ffi::c_double,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dilists {
    pub a: ::core::ffi::c_double,
    pub b: ::core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dlist3 {
    pub a: ::core::ffi::c_double,
    pub b: ::core::ffi::c_int,
    pub c: ::core::ffi::c_int,
}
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
#[no_mangle]
pub unsafe extern "C" fn qsort_int1(mut n: ::core::ffi::c_long, mut a: *mut ::core::ffi::c_int) {
    qsort(
        a as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const ilists, *const ilists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            ilists_cmp as unsafe extern "C" fn(*const ilists, *const ilists) -> ::core::ffi::c_int,
        )),
    );
}
#[no_mangle]
pub unsafe extern "C" fn qsort_int(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_int,
    mut b: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut AB: *mut ilists = ::core::ptr::null_mut::<ilists>();
    AB = malloc((::core::mem::size_of::<ilists>() as size_t).wrapping_mul(n as size_t))
        as *mut ilists;
    'port_c_scope_3089: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3164: {
                (*AB.offset(i as isize)).a = *a.offset((i + 1 as ::core::ffi::c_int) as isize);
                (*AB.offset(i as isize)).b = *b.offset((i + 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    qsort(
        AB as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<ilists>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const ilists, *const ilists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            ilists_cmp as unsafe extern "C" fn(*const ilists, *const ilists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_3091: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3105: {
                *a.offset((i + 1 as ::core::ffi::c_int) as isize) = (*AB.offset(i as isize)).a;
                *b.offset((i + 1 as ::core::ffi::c_int) as isize) = (*AB.offset(i as isize)).b;
            }
            i += 1;
        }
    }
    free(AB as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn qsort_int3(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_int,
    mut b: *mut ::core::ffi::c_int,
    mut c: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut ABC: *mut ilist3 = ::core::ptr::null_mut::<ilist3>();
    ABC = malloc((::core::mem::size_of::<ilist3>() as size_t).wrapping_mul(n as size_t))
        as *mut ilist3;
    'port_c_scope_3229: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3322: {
                (*ABC.offset(i as isize)).a = *a.offset(i as isize);
                (*ABC.offset(i as isize)).b = *b.offset(i as isize);
                (*ABC.offset(i as isize)).c = *c.offset(i as isize);
            }
            i += 1;
        }
    }
    qsort(
        ABC as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<ilist3>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const ilists, *const ilists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            ilists_cmp as unsafe extern "C" fn(*const ilists, *const ilists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_3231: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3253: {
                *a.offset(i as isize) = (*ABC.offset(i as isize)).a;
                *b.offset(i as isize) = (*ABC.offset(i as isize)).b;
                *c.offset(i as isize) = (*ABC.offset(i as isize)).c;
            }
            i += 1;
        }
    }
    free(ABC as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn qsort_double(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut AB: *mut dlists = ::core::ptr::null_mut::<dlists>();
    AB = malloc((::core::mem::size_of::<dlists>() as size_t).wrapping_mul(n as size_t))
        as *mut dlists;
    'port_c_scope_3395: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3511: {
                (*AB.offset(i as isize)).a = *a.offset((i + 1 as ::core::ffi::c_int) as isize);
                (*AB.offset(i as isize)).b = *b.offset((i + 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    qsort(
        AB as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<dlists>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            dlists_cmp as unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_3397: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3418: {
                *a.offset((i + 1 as ::core::ffi::c_int) as isize) = (*AB.offset(i as isize)).a;
                *b.offset((i + 1 as ::core::ffi::c_int) as isize) = (*AB.offset(i as isize)).b;
            }
            i += 1;
        }
    }
    free(AB as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn qsort_double_int(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut AB: *mut dilists = ::core::ptr::null_mut::<dilists>();
    AB = malloc((::core::mem::size_of::<dilists>() as size_t).wrapping_mul(n as size_t))
        as *mut dilists;
    'port_c_scope_3574: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3652: {
                (*AB.offset(i as isize)).a = *a.offset(i as isize);
                (*AB.offset(i as isize)).b = *b.offset(i as isize);
            }
            i += 1;
        }
    }
    qsort(
        AB as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<dilists>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            dlists_cmp as unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_3576: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3597: {
                *a.offset(i as isize) = (*AB.offset(i as isize)).a;
                *b.offset(i as isize) = (*AB.offset(i as isize)).b;
            }
            i += 1;
        }
    }
    free(AB as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn qsort_double_int2(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut AB: *mut dilists = ::core::ptr::null_mut::<dilists>();
    AB = malloc((::core::mem::size_of::<dilists>() as size_t).wrapping_mul(n as size_t))
        as *mut dilists;
    'port_c_scope_3710: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3809: {
                (*AB.offset(i as isize)).a = *a.offset(i as isize);
                (*AB.offset(i as isize)).b = *b.offset(i as isize);
            }
            i += 1;
        }
    }
    qsort(
        AB as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<dilists>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            dlists_cmp2 as unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_3712: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3724: {
                *a.offset(i as isize) = (*AB.offset(i as isize)).a;
                *b.offset(i as isize) = (*AB.offset(i as isize)).b;
            }
            i += 1;
        }
    }
    free(AB as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn qsort_double3(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_int,
    mut c: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut ABC: *mut dlist3 = ::core::ptr::null_mut::<dlist3>();
    ABC = malloc((::core::mem::size_of::<dlist3>() as size_t).wrapping_mul(n as size_t))
        as *mut dlist3;
    'port_c_scope_3868: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3967: {
                (*ABC.offset(i as isize)).a = *a.offset((i + 1 as ::core::ffi::c_int) as isize);
                (*ABC.offset(i as isize)).b = *b.offset((i + 1 as ::core::ffi::c_int) as isize);
                (*ABC.offset(i as isize)).c = *c.offset((i + 1 as ::core::ffi::c_int) as isize);
            }
            i += 1;
        }
    }
    qsort(
        ABC as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<dlist3>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            dlists_cmp as unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_3870: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_3892: {
                *a.offset((i + 1 as ::core::ffi::c_int) as isize) = (*ABC.offset(i as isize)).a;
                *b.offset((i + 1 as ::core::ffi::c_int) as isize) = (*ABC.offset(i as isize)).b;
                *c.offset((i + 1 as ::core::ffi::c_int) as isize) = (*ABC.offset(i as isize)).c;
            }
            i += 1;
        }
    }
    free(ABC as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn qsort_double3B(
    mut n: ::core::ffi::c_long,
    mut a: *mut ::core::ffi::c_double,
    mut b: *mut ::core::ffi::c_int,
    mut c: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut ABC: *mut dlist3 = ::core::ptr::null_mut::<dlist3>();
    ABC = malloc((::core::mem::size_of::<dlist3>() as size_t).wrapping_mul(n as size_t))
        as *mut dlist3;
    'port_c_scope_4046: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_4129: {
                (*ABC.offset(i as isize)).a = *a.offset(i as isize);
                (*ABC.offset(i as isize)).b = *b.offset(i as isize);
                (*ABC.offset(i as isize)).c = *c.offset(i as isize);
            }
            i += 1;
        }
    }
    qsort(
        ABC as *mut ::core::ffi::c_void,
        n as size_t,
        ::core::mem::size_of::<dlist3>() as size_t,
        ::core::mem::transmute::<
            Option<unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int>,
            __compar_fn_t,
        >(Some(
            dlists_cmp as unsafe extern "C" fn(*const dlists, *const dlists) -> ::core::ffi::c_int,
        )),
    );
    'port_c_scope_4048: {
        i = 0 as ::core::ffi::c_int;
        while (i as ::core::ffi::c_long) < n {
            'port_c_scope_4060: {
                *a.offset(i as isize) = (*ABC.offset(i as isize)).a;
                *b.offset(i as isize) = (*ABC.offset(i as isize)).b;
                *c.offset(i as isize) = (*ABC.offset(i as isize)).c;
            }
            i += 1;
        }
    }
    free(ABC as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn dlists_cmp(
    mut x: *const dlists,
    mut y: *const dlists,
) -> ::core::ffi::c_int {
    return if (*x).a < (*y).a {
        -(1 as ::core::ffi::c_int)
    } else if (*y).a < (*x).a {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn dlists_cmp2(
    mut x: *const dlists,
    mut y: *const dlists,
) -> ::core::ffi::c_int {
    return if (*x).a < (*y).a {
        1 as ::core::ffi::c_int
    } else if (*y).a < (*x).a {
        -(1 as ::core::ffi::c_int)
    } else {
        0 as ::core::ffi::c_int
    };
}
#[no_mangle]
pub unsafe extern "C" fn ilists_cmp(
    mut x: *const ilists,
    mut y: *const ilists,
) -> ::core::ffi::c_int {
    return if (*x).a < (*y).a {
        -(1 as ::core::ffi::c_int)
    } else if (*y).a < (*x).a {
        1 as ::core::ffi::c_int
    } else {
        0 as ::core::ffi::c_int
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
