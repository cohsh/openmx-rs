// Original source: source/TRAN_Credit.c.
// /**********************************************************************
//   TRAN_Credit.c:
//
//   TRAN_Credit.c is a subroutine to show a credit.
//
//   Log of TRAN_Credit.c:
//
//      24/July/2008  Released by H.Kino and T.Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
}
pub type MPI_Comm = *mut ompi_communicator_t;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Credit(mut comm1: MPI_Comm) {
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(comm1, &raw mut myid);
    if myid == Host_ID {
        'port_c_scope_6367: {
            printf(
                b"\n***********************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"***********************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" Welcome to the NEGF extension\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b" The prototype fortran code: by Hisashi Kondo.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" The current version: by Hiori Kino and Taisuke Ozaki.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"***********************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"***********************************************************\n\n\n\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
