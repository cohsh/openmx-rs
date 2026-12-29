// Original source: source/TRAN_Set_MP.c.
// /**********************************************************************
//   TRAN_Set_MP.c:
//
//   TRAN_Set_MP.c is a subroutine to set an array 'MP'.
//
//   Log of TRAN_Set_MP.c:
//
//      11/Dec/2005   Released by H.Kino
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
#[no_mangle]
pub unsafe extern "C" fn TRAN_Set_MP(
    mut job: ::core::ffi::c_int,
    mut atomnum: ::core::ffi::c_int,
    mut WhatSpecies: *mut ::core::ffi::c_int,
    mut Spe_Total_CNO: *mut ::core::ffi::c_int,
    mut NUM: *mut ::core::ffi::c_int,
    mut MP: *mut ::core::ffi::c_int,
) {
    let mut Anum: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    Anum = 1 as ::core::ffi::c_int;
    'port_c_scope_2331: {
        i = 1 as ::core::ffi::c_int;
        while i <= atomnum {
            'port_c_scope_2345: {
                if job != 0 {
                    *MP.offset(i as isize) = Anum;
                }
                wanA = *WhatSpecies.offset(i as isize);
                tnoA = *Spe_Total_CNO.offset(wanA as isize);
                Anum = Anum + tnoA;
            }
            i += 1;
        }
    }
    *NUM = Anum - 1 as ::core::ffi::c_int;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}
