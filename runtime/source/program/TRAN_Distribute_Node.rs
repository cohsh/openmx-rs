// Original source: source/TRAN_Distribute_Node.c.
// /**********************************************************************
//   TRAN_Distribute_Node.c:
//
//   TRAN_Distribute_Node.c is a subroutine to set data for the MPI calculation.
//   to the electrodes.
//
//   Log of TRAN_Distribute_Node.c:
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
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
#[no_mangle]
pub unsafe extern "C" fn TRAN_Distribute_Node(
    mut Start: ::core::ffi::c_int,
    mut End: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut IDStart: *mut ::core::ffi::c_int,
    mut IDEnd: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_3026: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_3030: {
                *IDStart.offset(i as isize) =
                    Start + (End + 1 as ::core::ffi::c_int - Start) * i / numprocs;
                *IDEnd.offset(i as isize) = Start
                    + (End + 1 as ::core::ffi::c_int - Start) * (i + 1 as ::core::ffi::c_int)
                        / numprocs
                    - 1 as ::core::ffi::c_int;
                if *IDStart.offset(i as isize) > *IDEnd.offset(i as isize) {
                    'port_c_scope_3035: {
                        *IDStart.offset(i as isize) = -(1 as ::core::ffi::c_int);
                        *IDEnd.offset(i as isize) = -(1 as ::core::ffi::c_int);
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Distribute_Node_Idx(
    mut Start: ::core::ffi::c_int,
    mut End: ::core::ffi::c_int,
    mut numprocs: ::core::ffi::c_int,
    mut eachiwmax: ::core::ffi::c_int,
    mut Idxlist: *mut *mut ::core::ffi::c_int,
) {
    let mut start: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut end: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut ID: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    start = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    end = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    TRAN_Distribute_Node(Start, End, numprocs, start, end);
    'port_c_scope_3144: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_3165: {
                if eachiwmax
                    < *end.offset(ID as isize) - *start.offset(ID as isize)
                        + 1 as ::core::ffi::c_int
                {
                    'port_c_scope_3237: {
                        printf(
                            b"error in TRAN_Distribute_Node_Idx\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        exit(0 as ::core::ffi::c_int);
                    }
                }
                'port_c_scope_3167: {
                    i = 0 as ::core::ffi::c_int;
                    while i < eachiwmax {
                        *(*Idxlist.offset(ID as isize)).offset(i as isize) =
                            -(1 as ::core::ffi::c_int);
                        i += 1;
                    }
                }
                'port_c_scope_3168: {
                    i = *start.offset(ID as isize);
                    while i <= *end.offset(ID as isize) {
                        'port_c_scope_3172: {
                            *(*Idxlist.offset(ID as isize))
                                .offset((i - *start.offset(ID as isize)) as isize) = i;
                        }
                        i += 1;
                    }
                }
            }
            ID += 1;
        }
    }
    free(end as *mut ::core::ffi::c_void);
    free(start as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
