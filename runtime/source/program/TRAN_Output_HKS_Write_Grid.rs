// Original source: source/TRAN_Output_HKS_Write_Grid.c.
// /**********************************************************************
//   TRAN_Output_HKS_Write_Grid.c:
//
//   TRAN_Output_HKS_Write_Grid.c is a subroutine to save and load data
//   on grid of leads
//
//   Log of TRAN_Output_HKS_Write_Grid.c:
//
//      11/Dec/2005   Released by H. Kino
//      24/Apr/2012   Rewritten by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);

    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Recv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        status: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn MPI_Send(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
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
pub type MPI_Datatype = *mut ompi_datatype_t;
pub type MPI_Request = *mut ompi_request_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ompi_status_public_t {
    pub MPI_SOURCE: ::core::ffi::c_int,
    pub MPI_TAG: ::core::ffi::c_int,
    pub MPI_ERROR: ::core::ffi::c_int,
    pub _cancelled: ::core::ffi::c_int,
    pub _ucount: size_t,
}
pub type MPI_Status = ompi_status_public_t;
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
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn TRAN_Output_HKS_Write_Grid(
    mut comm1: MPI_Comm,
    mut mode: ::core::ffi::c_int,
    mut Ngrid1: ::core::ffi::c_int,
    mut Ngrid2: ::core::ffi::c_int,
    mut Ngrid3: ::core::ffi::c_int,
    mut data: *mut ::core::ffi::c_double,
    mut data1: *mut ::core::ffi::c_double,
    mut data2: *mut ::core::ffi::c_double,
    mut fp: *mut FILE,
) {
    let mut tag: ::core::ffi::c_int = 99 as ::core::ffi::c_int;
    let mut size: ::core::ffi::c_int = 0;
    let mut BN_AB: ::core::ffi::c_int = 0;
    let mut Nb: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut v: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    MPI_Comm_rank(comm1, &raw mut myid);
    MPI_Comm_size(comm1, &raw mut numprocs);
    N2D = Ngrid1 * Ngrid2;
    size =
        ((N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs + 2 as ::core::ffi::c_int) * Ngrid3;
    v = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(size as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_8797: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_8810: {
                Nb = ((ID + 1 as ::core::ffi::c_int) * N2D + numprocs - 1 as ::core::ffi::c_int)
                    / numprocs
                    * Ngrid3
                    - (ID * N2D + numprocs - 1 as ::core::ffi::c_int) / numprocs * Ngrid3;
                if ID == myid {
                    'port_c_scope_8876: {
                        if mode == 0 as ::core::ffi::c_int {
                            'port_c_scope_8907: {
                                'port_c_scope_8957: {
                                    BN_AB = 0 as ::core::ffi::c_int;
                                    while BN_AB < Nb {
                                        'port_c_scope_8961: {
                                            *v.offset(BN_AB as isize) =
                                                *data.offset(BN_AB as isize);
                                        }
                                        BN_AB += 1;
                                    }
                                }
                            }
                        } else if mode == 1 as ::core::ffi::c_int {
                            'port_c_scope_8910: {
                                'port_c_scope_8911: {
                                    BN_AB = 0 as ::core::ffi::c_int;
                                    while BN_AB < Nb {
                                        'port_c_scope_8915: {
                                            *v.offset(BN_AB as isize) = *data
                                                .offset(BN_AB as isize)
                                                + *data1.offset(BN_AB as isize)
                                                - 2.0f64 * *data2.offset(BN_AB as isize);
                                        }
                                        BN_AB += 1;
                                    }
                                }
                            }
                        }
                        if myid != Host_ID {
                            'port_c_scope_8880: {
                                MPI_Send(
                                    v as *const ::core::ffi::c_void,
                                    Nb,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    Host_ID,
                                    tag,
                                    comm1,
                                );
                            }
                        }
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_8815: {
                        if myid != ID {
                            'port_c_scope_8833: {
                                MPI_Recv(
                                    v as *mut ::core::ffi::c_void,
                                    Nb,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    ID,
                                    tag,
                                    comm1,
                                    &raw mut stat,
                                );
                            }
                        }
                        fwrite(
                            v as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            Nb as size_t,
                            fp,
                        );
                    }
                }
            }
            ID += 1;
        }
    }
    free(v as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::ompi_predefined_datatype_t;
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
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
pub struct ompi_datatype_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_request_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
