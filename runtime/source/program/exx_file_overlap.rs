// Original source: source/exx_file_overlap.c.
// /*----------------------------------------------------------------------
//   exx_file_overlap.c
//
//   Coded by M. Toyoda, 25/NOV/2009
// ----------------------------------------------------------------------*/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    #[link_name = "port_fread"]
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn fseek(
        __stream: *mut FILE,
        __off: ::core::ffi::c_long,
        __whence: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn EXX_Error(
        msg: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );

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
pub const SEEK_SET: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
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
pub const EXX_ROOT_RANK: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();
#[no_mangle]
pub unsafe extern "C" fn EXX_File_Overlap_Write(
    mut ndglf: ::core::ffi::c_int,
    mut nop_local: ::core::ffi::c_int,
    mut nbmax: ::core::ffi::c_int,
    mut jmax: ::core::ffi::c_int,
    mut buf: *mut *mut ::core::ffi::c_double,
    mut path: *const ::core::ffi::c_char,
) {
    let mut myrank: ::core::ffi::c_int = 0;
    let mut nproc: ::core::ffi::c_int = 0;
    let mut nd1: ::core::ffi::c_int = 0;
    let mut iop: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut nd: size_t = 0;
    let mut sz: size_t = 0;
    let mut comm: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut buf_s: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut nop_remote: ::core::ffi::c_int = 0;
    let mut iproc: ::core::ffi::c_int = 0;
    comm = CGlobals::g_exx_mpicomm;
    MPI_Comm_rank(comm, &raw mut myrank);
    MPI_Comm_size(comm, &raw mut nproc);
    nd = (ndglf * nbmax * nbmax) as size_t;
    if EXX_ROOT_RANK == myrank {
        'port_c_scope_7346: {
            fp = fopen(path, b"wb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
            if fp.is_null() {
                'port_c_scope_7617: {
                    EXX_Error(
                        b"failed to open file\0" as *const u8 as *const ::core::ffi::c_char,
                        b"exx_file_overlap.c\0" as *const u8 as *const ::core::ffi::c_char,
                        53 as ::core::ffi::c_int,
                    );
                }
            }
            'port_c_scope_7420: {
                iop = 0 as ::core::ffi::c_int;
                while iop < nop_local {
                    'port_c_scope_7573: {
                        sz = fwrite(
                            *buf.offset(iop as isize) as *const ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            nd,
                            fp,
                        ) as size_t;
                        if sz != nd {
                            'port_c_scope_7577: {
                                EXX_Error(
                                    b"file io failed\0" as *const u8 as *const ::core::ffi::c_char,
                                    b"exx_file_overlap.c\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    58 as ::core::ffi::c_int,
                                );
                            }
                        }
                    }
                    iop += 1;
                }
            }
            buf_s = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(nd),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_7422: {
                iproc = 1 as ::core::ffi::c_int;
                while iproc < nproc {
                    'port_c_scope_7443: {
                        MPI_Recv(
                            &raw mut nop_remote as *mut ::core::ffi::c_void,
                            1 as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            iproc,
                            0 as ::core::ffi::c_int,
                            CGlobals::g_exx_mpicomm,
                            &raw mut stat,
                        );
                        'port_c_scope_7445: {
                            iop = 0 as ::core::ffi::c_int;
                            while iop < nop_remote {
                                'port_c_scope_7449: {
                                    MPI_Recv(
                                        buf_s.offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double
                                            as *mut ::core::ffi::c_void,
                                        nd as ::core::ffi::c_int,
                                        &raw mut CGlobals::ompi_mpi_double
                                            as *mut ::core::ffi::c_void
                                            as MPI_Datatype,
                                        iproc,
                                        2 as ::core::ffi::c_int * iop + 1 as ::core::ffi::c_int,
                                        comm,
                                        &raw mut stat,
                                    );
                                    sz = fwrite(
                                        buf_s as *const ::core::ffi::c_void,
                                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                                        nd,
                                        fp,
                                    ) as size_t;
                                    if sz != nd {
                                        'port_c_scope_7454: {
                                            EXX_Error(
                                                b"file io failed\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                b"exx_file_overlap.c\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                69 as ::core::ffi::c_int,
                                            );
                                        }
                                    }
                                }
                                iop += 1;
                            }
                        }
                    }
                    iproc += 1;
                }
            }
            free(buf_s as *mut ::core::ffi::c_void);
            fclose(fp);
        }
    } else {
        'port_c_scope_7347: {
            MPI_Send(
                &raw mut nop_local as *const ::core::ffi::c_void,
                1 as ::core::ffi::c_int,
                &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void as MPI_Datatype,
                0 as ::core::ffi::c_int,
                0 as ::core::ffi::c_int,
                comm,
            );
            'port_c_scope_7349: {
                iop = 0 as ::core::ffi::c_int;
                while iop < nop_local {
                    'port_c_scope_7353: {
                        MPI_Send(
                            *buf.offset(iop as isize) as *const ::core::ffi::c_void,
                            nd as ::core::ffi::c_int,
                            &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                as MPI_Datatype,
                            0 as ::core::ffi::c_int,
                            2 as ::core::ffi::c_int * iop + 1 as ::core::ffi::c_int,
                            comm,
                        );
                    }
                    iop += 1;
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn EXX_File_Overlap_Read(
    mut ndglf: ::core::ffi::c_int,
    mut nbmax: ::core::ffi::c_int,
    mut jmax: ::core::ffi::c_int,
    mut iop: ::core::ffi::c_int,
    mut buf: *mut ::core::ffi::c_double,
    mut path: *const ::core::ffi::c_char,
) {
    let mut nd: size_t = 0;
    let mut sz: size_t = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    fp = fopen(path, b"rb\0" as *const u8 as *const ::core::ffi::c_char) as *mut FILE;
    if fp.is_null() {
        'port_c_scope_7768: {
            EXX_Error(
                b"failed to open file\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_file_overlap.c\0" as *const u8 as *const ::core::ffi::c_char,
                106 as ::core::ffi::c_int,
            );
        }
    }
    nd = (ndglf * nbmax * nbmax) as size_t;
    fseek(
        fp,
        (iop as size_t)
            .wrapping_mul(nd)
            .wrapping_mul(::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            as ::core::ffi::c_long,
        SEEK_SET,
    );
    sz = fread(
        buf as *mut ::core::ffi::c_void,
        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
        nd,
        fp,
    ) as size_t;
    if sz != nd {
        'port_c_scope_7708: {
            EXX_Error(
                b"file io error\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx_file_overlap.c\0" as *const u8 as *const ::core::ffi::c_char,
                115 as ::core::ffi::c_int,
            );
        }
    }
    fclose(fp);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{ompi_predefined_datatype_t, MPI_Comm};
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut g_exx_mpicomm: MPI_Comm;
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
pub struct ompi_predefined_datatype_t {
    _private: [u8; 0],
}
