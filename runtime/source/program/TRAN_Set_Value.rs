// Original source: source/TRAN_Set_Value.c.
// /**********************************************************************
//   TRAN_Set_Value.c:
//
//   TRAN_Set_Value.c is a subroutine to initialize A.
//
//   Log of TRAN_Set_Value.c:
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
#[no_mangle]
pub unsafe extern "C" fn TRAN_Set_Value_double(
    mut A: *mut dcomplex,
    mut n: ::core::ffi::c_int,
    mut a: ::core::ffi::c_double,
    mut b: ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    'port_c_scope_6476: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_6480: {
                (*A.offset(i as isize)).r = a;
                (*A.offset(i as isize)).i = b;
            }
            i += 1;
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
