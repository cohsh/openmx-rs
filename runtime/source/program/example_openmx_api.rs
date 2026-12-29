// Original source: source/example_openmx_api.c.
// /**********************************************************************
//   example_openmx_api.c:
//
//     example_openmx_api.c is a minimal external C program showing
//     how to split MPI_COMM_WORLD into subcommunicators and call
//     the OpenMX API.
//
//  Log of example_openmx_api.h:
//
//     15/April/2026  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;

    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_split(
        comm: MPI_Comm,
        color: ::core::ffi::c_int,
        key: ::core::ffi::c_int,
        newcomm: *mut MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Init"]
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn omp_get_max_threads() -> ::core::ffi::c_int;
    fn openmx_api(
        mpi_commWD: MPI_Comm,
        omp_input_file: *const ::core::ffi::c_char,
        OMP_threadN: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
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
pub type MPI_Comm = *mut ompi_communicator_t;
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
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut world_rank: ::core::ffi::c_int = 0;
    let mut world_size: ::core::ffi::c_int = 0;
    let mut color: ::core::ffi::c_int = 0;
    let mut sub_rank: ::core::ffi::c_int = 0;
    let mut sub_size: ::core::ffi::c_int = 0;
    let mut nsplit: ::core::ffi::c_int = 0;
    let mut Nth_max: ::core::ffi::c_int = 0;
    let mut Nth: ::core::ffi::c_int = 0;
    let mut ierr: ::core::ffi::c_int = 0;
    let mut omx_input_files: [*const ::core::ffi::c_char; 100] =
        [::core::ptr::null::<::core::ffi::c_char>(); 100];
    let mut subcomm: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    MPI_Init(&raw mut argc, &raw mut argv);
    MPI_Comm_rank(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut world_rank,
    );
    MPI_Comm_size(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        &raw mut world_size,
    );
    Nth_max = omp_get_max_threads();
    Nth = 1 as ::core::ffi::c_int;
    if Nth_max < Nth {
        'port_c_scope_7718: {
            MPI_Finalize();
            return 1 as ::core::ffi::c_int;
        }
    }
    nsplit = 2 as ::core::ffi::c_int;
    omx_input_files[0 as ::core::ffi::c_int as usize] =
        b"./Methane.dat\0" as *const u8 as *const ::core::ffi::c_char;
    omx_input_files[1 as ::core::ffi::c_int as usize] =
        b"./Cdia.dat\0" as *const u8 as *const ::core::ffi::c_char;
    if nsplit > world_size {
        'port_c_scope_7666: {
            if world_rank == 0 as ::core::ffi::c_int {
                'port_c_scope_7675: {
                    fprintf(
                        CGlobals::stderr,
                        b"Error: Nsplit = %d is larger than the number of MPI processes = %d.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        nsplit,
                        world_size,
                    );
                }
            }
            MPI_Finalize();
            return 1 as ::core::ffi::c_int;
        }
    }
    color = world_rank * nsplit / world_size;
    MPI_Comm_split(
        &raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm,
        color,
        world_rank,
        &raw mut subcomm,
    );
    MPI_Comm_rank(subcomm, &raw mut sub_rank);
    MPI_Comm_size(subcomm, &raw mut sub_size);
    ierr = openmx_api(subcomm, omx_input_files[color as usize], Nth);
    MPI_Barrier(&raw mut CGlobals::ompi_mpi_comm_world as *mut ::core::ffi::c_void as MPI_Comm);
    MPI_Comm_free(&raw mut subcomm);
    MPI_Finalize();
    return ierr;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{ompi_predefined_communicator_t, FILE};
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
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
#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}
