// Original source: source/chi_symmetry.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn realloc(__ptr: *mut ::core::ffi::c_void, __size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn memcpy(
        __dest: *mut ::core::ffi::c_void,
        __src: *const ::core::ffi::c_void,
        __n: size_t,
    ) -> *mut ::core::ffi::c_void;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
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
pub const DIM: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
pub unsafe extern "C" fn generate_combinations(
    mut p: ::core::ffi::c_int,
    mut start: ::core::ffi::c_int,
    mut depth: ::core::ffi::c_int,
    mut current: *mut ::core::ffi::c_int,
    mut combo_list: *mut *mut *mut ::core::ffi::c_int,
    mut combo_count: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    if depth == p {
        'port_c_scope_2093: {
            *combo_list = realloc(
                *combo_list as *mut ::core::ffi::c_void,
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((*combo_count + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            let fresh0 = &raw mut *(*combo_list).offset(*combo_count as isize);
            *fresh0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(p as size_t),
            ) as *mut ::core::ffi::c_int;
            memcpy(
                *(*combo_list).offset(*combo_count as isize) as *mut ::core::ffi::c_void,
                current as *const ::core::ffi::c_void,
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(p as size_t),
            );
            *combo_count += 1;
            return;
        }
    }
    'port_c_scope_2048: {
        i = start;
        while i < DIM {
            'port_c_scope_2052: {
                *current.offset(depth as isize) = i;
                generate_combinations(
                    p,
                    i,
                    depth + 1 as ::core::ffi::c_int,
                    current,
                    combo_list,
                    combo_count,
                );
            }
            i += 1;
        }
    };
}
pub unsafe extern "C" fn init_independent_components(
    mut p: ::core::ffi::c_int,
    mut out_list: *mut *mut *mut ::core::ffi::c_int,
    mut out_count: *mut ::core::ffi::c_int,
) {
    let mut buffer: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    *out_count = 0 as ::core::ffi::c_int;
    *out_list = NULL.cast::<*mut ::core::ffi::c_int>();
    buffer =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(p as size_t))
            as *mut ::core::ffi::c_int;
    generate_combinations(
        p,
        0 as ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
        buffer,
        out_list,
        out_count,
    );
    free(buffer as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn equal_indices(
    mut a: *const ::core::ffi::c_int,
    mut b: *const ::core::ffi::c_int,
    mut p: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_2243: {
        i = 0 as ::core::ffi::c_int;
        while i < p {
            'port_c_scope_2249: {
                if *a.offset(i as isize) != *b.offset(i as isize) {
                    return 0 as ::core::ffi::c_int;
                }
            }
            i += 1;
        }
    }
    return 1 as ::core::ffi::c_int;
}
pub unsafe extern "C" fn map_to_independent(
    mut p: ::core::ffi::c_int,
    mut idx: *const ::core::ffi::c_int,
    mut ind_list: *mut *mut ::core::ffi::c_int,
    mut ind_count: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut sorted: *mut ::core::ffi::c_int =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(p as size_t))
            as *mut ::core::ffi::c_int;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut result: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
    'port_c_scope_2285: {
        i = 0 as ::core::ffi::c_int;
        while i < p {
            *sorted.offset(i as isize) = *idx.offset(i as isize);
            i += 1;
        }
    }
    'port_c_scope_2286: {
        i = 0 as ::core::ffi::c_int;
        while i < p - 1 as ::core::ffi::c_int {
            'port_c_scope_2351: {
                'port_c_scope_2352: {
                    j = i + 1 as ::core::ffi::c_int;
                    while j < p {
                        'port_c_scope_2356: {
                            if *sorted.offset(i as isize) > *sorted.offset(j as isize) {
                                'port_c_scope_2359: {
                                    let mut tmp: ::core::ffi::c_int = *sorted.offset(i as isize);
                                    *sorted.offset(i as isize) = *sorted.offset(j as isize);
                                    *sorted.offset(j as isize) = tmp;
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
    'port_c_scope_2287: {
        i = 0 as ::core::ffi::c_int;
        while i < ind_count {
            if equal_indices(sorted, *ind_list.offset(i as isize), p) != 0 {
                result = i;
                break;
            } else {
                i += 1;
            }
        }
    }
    free(sorted as *mut ::core::ffi::c_void);
    return result;
}
pub unsafe fn main() -> ::core::ffi::c_int {
    let mut p: ::core::ffi::c_int = 3 as ::core::ffi::c_int;
    let mut independent_list: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut independent_count: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut full_idx: *mut ::core::ffi::c_int =
        malloc((::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(p as size_t))
            as *mut ::core::ffi::c_int;
    *full_idx.offset(0 as ::core::ffi::c_int as isize) = 2 as ::core::ffi::c_int;
    *full_idx.offset(1 as ::core::ffi::c_int as isize) = 1 as ::core::ffi::c_int;
    *full_idx.offset(2 as ::core::ffi::c_int as isize) = 2 as ::core::ffi::c_int;
    ::core::ptr::write_volatile(
        full_idx.wrapping_offset(3 as ::core::ffi::c_int as isize),
        0 as ::core::ffi::c_int,
    );
    init_independent_components(p, &raw mut independent_list, &raw mut independent_count);
    printf(
        b"Independent components for p=%d (total %d):\n\0" as *const u8
            as *const ::core::ffi::c_char,
        p,
        independent_count,
    );
    'port_c_scope_2462: {
        i = 0 as ::core::ffi::c_int;
        while i < independent_count {
            'port_c_scope_2595: {
                let mut j: ::core::ffi::c_int = 0;
                printf(b"[%2d] (\0" as *const u8 as *const ::core::ffi::c_char, i);
                'port_c_scope_2598: {
                    j = 0 as ::core::ffi::c_int;
                    while j < p {
                        'port_c_scope_2608: {
                            printf(
                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                *(*independent_list.offset(i as isize)).offset(j as isize),
                            );
                            if j < p - 1 as ::core::ffi::c_int {
                                printf(b",\0" as *const u8 as *const ::core::ffi::c_char);
                            }
                        }
                        j += 1;
                    }
                }
                printf(b")\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            i += 1;
        }
    }
    let mut map_index: ::core::ffi::c_int =
        map_to_independent(p, full_idx, independent_list, independent_count);
    printf(b"full_idx { \0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_2465: {
        i = 0 as ::core::ffi::c_int;
        while i < p {
            'port_c_scope_2548: {
                printf(
                    b"%c\0" as *const u8 as *const ::core::ffi::c_char,
                    'x' as i32 + *full_idx.offset(i as isize),
                );
                if i < p - 1 as ::core::ffi::c_int {
                    printf(b", \0" as *const u8 as *const ::core::ffi::c_char);
                }
            }
            i += 1;
        }
    }
    printf(
        b" } maps to independent index [%d]\n\0" as *const u8 as *const ::core::ffi::c_char,
        map_index,
    );
    free(full_idx as *mut ::core::ffi::c_void);
    'port_c_scope_2468: {
        i = 0 as ::core::ffi::c_int;
        while i < independent_count {
            'port_c_scope_2482: {
                free(*independent_list.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(independent_list as *mut ::core::ffi::c_void);
    return 0 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

// Rust-only optional test access; original private functions/bodies unchanged.
#[cfg(feature = "port-test-probes")]
pub mod port_test_probe;
