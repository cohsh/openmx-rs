// Original source: source/test_mpi4.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;

    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn MPI_Isend(
        buf: *const ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        dest: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        request: *mut MPI_Request,
    ) -> ::core::ffi::c_int;
    fn MPI_Recv(
        buf: *mut ::core::ffi::c_void,
        count: ::core::ffi::c_int,
        datatype: MPI_Datatype,
        source: ::core::ffi::c_int,
        tag: ::core::ffi::c_int,
        comm: MPI_Comm,
        status: *mut MPI_Status,
    ) -> ::core::ffi::c_int;
    fn MPI_Wait(request: *mut MPI_Request, status: *mut MPI_Status) -> ::core::ffi::c_int;
    fn gettimeofday(__tv: *mut timeval, __tz: *mut ::core::ffi::c_void) -> ::core::ffi::c_int;
}
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
pub type __time_t = ::core::ffi::c_long;
pub type __suseconds_t = ::core::ffi::c_long;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __time_t,
    pub tv_usec: __suseconds_t,
}
pub type size_t = usize;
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
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type EXX_t = EXX_Struct;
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
pub const asize1: ::core::ffi::c_int = 819200 as ::core::ffi::c_int;
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut count: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut SndA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut SndB: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut RcvA: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut RcvB: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Init(&raw mut argc, &raw mut argv);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    SndA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12576: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_12948: {
                let fresh0 = &raw mut *SndA.offset(i as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(asize1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    RcvA = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12578: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_12910: {
                let fresh1 = &raw mut *RcvA.offset(i as isize);
                *fresh1 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(asize1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    RcvB = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(numprocs as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_12580: {
        i = 0 as ::core::ffi::c_int;
        while i < numprocs {
            'port_c_scope_12871: {
                let fresh2 = &raw mut *RcvB.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(asize1 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    printf(
        b"numprocs=%2d myid=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
        numprocs,
        myid,
    );
    'port_c_scope_12582: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_12828: {
                *(*SndA.offset(myid as isize)).offset(i as isize) =
                    cos(myid as ::core::ffi::c_double * i as ::core::ffi::c_double);
            }
            i += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TStime);
    'port_c_scope_12586: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_12764: {
                if ID != myid {
                    'port_c_scope_12767: {
                        MPI_Isend(
                            (*SndA.offset(myid as isize)).offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *const ::core::ffi::c_void,
                            asize1,
                            MPI_DOUBLE,
                            ID,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut request,
                        );
                    }
                }
            }
            ID += 1;
        }
    }
    'port_c_scope_12587: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_12673: {
                if ID != myid {
                    'port_c_scope_12676: {
                        MPI_Recv(
                            (*RcvA.offset(ID as isize)).offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            asize1 / 2 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            ID,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                        MPI_Recv(
                            (*RcvB.offset(ID as isize)).offset(0 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double
                                as *mut ::core::ffi::c_void,
                            asize1 / 2 as ::core::ffi::c_int,
                            MPI_DOUBLE,
                            ID,
                            tag,
                            CGlobals::mpi_comm_level1,
                            &raw mut stat,
                        );
                    }
                }
            }
            ID += 1;
        }
    }
    MPI_Wait(&raw mut request, &raw mut stat);
    MPI_Barrier(CGlobals::mpi_comm_level1);
    dtime(&raw mut TEtime);
    sum = 0.0f64;
    'port_c_scope_12592: {
        i = 0 as ::core::ffi::c_int;
        while i < asize1 {
            'port_c_scope_12622: {
                sum += *(*RcvA.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize);
            }
            i += 1;
        }
    }
    printf(
        b"myid=%2d elapsed time = %15.10f sum=%15.12f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        myid,
        TEtime - TStime,
        sum,
    );
    MPI_Finalize();
    return 0;
}
pub unsafe extern "C" fn dtime(mut t: *mut ::core::ffi::c_double) {
    let mut timev: timeval = timeval {
        tv_sec: 0,
        tv_usec: 0,
    };
    gettimeofday(&raw mut timev, NULL);
    *t = timev.tv_sec as ::core::ffi::c_double + timev.tv_usec as ::core::ffi::c_double * 1e-6f64;
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
    pub static mut mpi_comm_level1: MPI_Comm =
        ::core::ptr::null::<ompi_communicator_t>() as *mut ompi_communicator_t;
    pub static mut MPI_COMM_WORLD1: MPI_Comm =
        ::core::ptr::null::<ompi_communicator_t>() as *mut ompi_communicator_t;
    pub static mut SpeName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut SpeBasis: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut SpeBasisName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut SpeVPS: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut Spe_AtomicMass: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut EH0_scaling: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut SO_factor: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Hub_U_Basis: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Hund_J_Basis: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Nonzero_UJ: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut Coulomb_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut AMF_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Bessel_j_Array0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Bessel_h_Array0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut OrbPol_flag: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Gxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut GxyzHistoryIn: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut GxyzHistoryR: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut His_Gxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut atom_Fixed_XYZ: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Cell_Gxyz: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut InitN_USpin: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut InitN_DSpin: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut InitMagneticMoment: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Angle0_Spin: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Angle1_Spin: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut InitAngle0_Spin: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut InitAngle1_Spin: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Angle0_Orbital: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Angle1_Orbital: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut OrbitalMoment: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Constraint_SpinAngle: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut InitAngle0_Orbital: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut InitAngle1_Orbital: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Orbital_Moment_XYZ: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Constraint_OrbitalAngle: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut WhatSpecies: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GridN_Atom: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut NormK: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Spe_Core_Charge: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut TGN_EH0: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut dv_EH0: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Spe_Num_Mesh_VPS: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_Num_Mesh_PAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_Total_VPS_Pro: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_Num_RVPS: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_PAO_LMAX: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_PAO_Mul: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_WhatAtom: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_Total_NO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_Total_CNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut SNAN_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut FNAN_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut FNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut SNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ONAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut natn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut ncn: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut natn_onan: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut ncn_onan1: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut ncn_onan2: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut ncn_onan3: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Dis: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut GridX_EH0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut GridY_EH0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut GridZ_EH0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Arho_EH0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Arho_EH0_Orb: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Wt_EH0: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut atv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut ratv: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut atv_ijk: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut MO_kpoint: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_PAO_XV: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_PAO_RV: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_Atomic_Den: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_Atomic_Den2: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_PAO_RWF: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Spe_RF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Spe_VPS_XV: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_VPS_RV: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_Vna: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_VH_Atom: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_Atomic_PCC: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_VNL: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Spe_VNLE: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Spe_VPS_List: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Spe_NLRF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut GListTAtoms1: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut GListTAtoms2: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut GridListAtom: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut CellListAtom: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut MGridListAtom: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Density_Grid: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Density_Grid_B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Density_Grid_D: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut ADensity_Grid_B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut PCCDensity_Grid_B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut PCCDensity_Grid_D: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Vxc_Grid: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Vxc_Grid_B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Vxc_Grid_D: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut RefVxc_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut RefVxc_Grid_B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut VNA_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut VNA_Grid_B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut VEF_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut VEF_Grid_B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut dVHart_Grid: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut dVHart_Grid_B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut dVHart_Periodic_Grid_B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Density_Periodic_Grid_B: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Vpot_Grid: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Vpot_Grid_B: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut ReVKSk: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut ImVKSk: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Residual_ReVKSk: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Residual_ImVKSk: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid =
        ::core::ptr::null::<*mut *mut Type_Orbs_Grid>() as *mut *mut *mut Type_Orbs_Grid;
    pub static mut COrbs_Grid: *mut *mut *mut Type_Orbs_Grid =
        ::core::ptr::null::<*mut *mut Type_Orbs_Grid>() as *mut *mut *mut Type_Orbs_Grid;
    pub static mut Orbs_Grid_FNAN: *mut *mut *mut *mut Type_Orbs_Grid =
        ::core::ptr::null::<*mut *mut *mut Type_Orbs_Grid>() as *mut *mut *mut *mut Type_Orbs_Grid;
    pub static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNOs_Num_predefined: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNO_Num: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut CWF_Guiding_AO: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut CWF_Num_predefined: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut CWF_file_Atoms: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut CWF_file_MOs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut CWF_Coef: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Num_CWF_MOs_Group: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut CWF_Guiding_MOs: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut CWF_Charge: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut CWF_Energy: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntH0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iHCH: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLP_L: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLP_p: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLP_CH: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut HisH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut HisH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut ResidualH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut ResidualH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut H_Hub: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iHNL0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntDS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut H_Zeeman_NCO: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut DM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Partial_DM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut DM_onsite: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut v_eff: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut NC_OcpN: *mut *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut *mut dcomplex>()
            as *mut *mut *mut *mut *mut *mut dcomplex;
    pub static mut NC_v_eff: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    pub static mut ResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut PDM: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut S12: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut NumOLG: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut RNUM: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut RNUM2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut RMI1: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut RMI2: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut NE_KGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut NE_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut NE_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut NE_T_k_op: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut HOMOs_Coef: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    pub static mut LUMOs_Coef: *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut dcomplex>() as *mut *mut *mut *mut *mut dcomplex;
    pub static mut Spe_Specified_Num: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Spe_Trans_Orbital: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut Spe_OpenCore_flag: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Spe_Spe2Ban: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Bulk_Num_HOMOs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Bulk_Num_LUMOs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Bulk_HOMO: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut CntCoes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntCoes_Species: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntOrb_Atoms: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut EV_S: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut IEV_S: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut M2G: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_M2G: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_M2G: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut VPS_j_dependency: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Projector_VNA: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut VNA_proj_ene: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Spe_VNA_Bessel: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Spe_CrudeVNA_Bessel: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Spe_ProductRF_Bessel: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA =
        ::core::ptr::null::<*mut *mut *mut *mut Type_DS_VNA>()
            as *mut *mut *mut *mut *mut Type_DS_VNA;
    pub static mut CntDS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA =
        ::core::ptr::null::<*mut *mut *mut *mut Type_DS_VNA>()
            as *mut *mut *mut *mut *mut Type_DS_VNA;
    pub static mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntHVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut CntHVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Krylov_U: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut First_Moment_EC: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Second_Moment_EC: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut EC_matrix: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut rlmax_EC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut rlmax_EC2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut EKC_core_size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut scale_rc_EKC: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut InvHessian: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Hessian: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut DecEkin: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut DecEv: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut DecEcon: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut DecEscc: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut DecEvdw: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut empty_occupation_spin: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut empty_occupation_orbital: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut QAO_coes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNAO1_pops: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut QAO2_coes: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    pub static mut pre_spin_moment: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut H_XMCD: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut zp: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut Rp: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut Ep: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut GL_Abscissae: [::core::ffi::c_double; 302] = [0.; 302];
    pub static mut GL_Weight: [::core::ffi::c_double; 302] = [0.; 302];
    pub static mut FineGL_Weight: [::core::ffi::c_double; 1502] = [0.; 1502];
    pub static mut FineGL_Abscissae: [::core::ffi::c_double; 1502] = [0.; 1502];
    pub static mut CoarseGL_Weight: [::core::ffi::c_double; 152] = [0.; 152];
    pub static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152] = [0.; 152];
    pub static mut GL_NormK: [::core::ffi::c_double; 302] = [0.; 302];
    pub static mut Atom_Symbol: [[::core::ffi::c_char; 4]; 104] = [[0; 4]; 104];
    pub static mut Atom_Weight: [::core::ffi::c_double; 104] = [0.; 104];
    pub static mut tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut tv_velocity: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut init_tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut Left_tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut Right_tv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut length_gtv: [::core::ffi::c_double; 4] = [0.; 4];
    pub static mut gtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut rgtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut gtv_FE: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut Stress_Tensor: [::core::ffi::c_double; 9] = [0.; 9];
    pub static mut UpV: ::core::ffi::c_double = 0.;
    pub static mut MD_applied_pressure: ::core::ffi::c_double = 0.;
    pub static mut MD_applied_pressure_flag: [::core::ffi::c_int; 3] = [0; 3];
    pub static mut Number_of_Electrons_Species_flag: ::core::ffi::c_int = 0;
    pub static mut Number_of_Electrons_Species: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut Grid_Origin: [::core::ffi::c_double; 4] = [0.; 4];
    pub static mut dipole_moment: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut TempPara: [[::core::ffi::c_double; 3]; 30] = [[0.; 3]; 30];
    pub static mut PrePara: [[::core::ffi::c_double; 3]; 30] = [[0.; 3]; 30];
    pub static mut MD_TimeStep: ::core::ffi::c_double = 0.;
    pub static mut ChemP: ::core::ffi::c_double = 0.;
    pub static mut Beta: ::core::ffi::c_double = 0.;
    pub static mut CN_Error: ::core::ffi::c_double = 0.;
    pub static mut E_Temp: ::core::ffi::c_double = 0.;
    pub static mut Original_E_Temp: ::core::ffi::c_double = 0.;
    pub static mut LNO_Occ_Cutoff: ::core::ffi::c_double = 0.;
    pub static mut BCR: ::core::ffi::c_double = 0.;
    pub static mut FCR: ::core::ffi::c_double = 0.;
    pub static mut orderN_LNO_Buffer: ::core::ffi::c_double = 0.;
    pub static mut Uxc1_dc: ::core::ffi::c_double = 0.;
    pub static mut Cell_Volume: ::core::ffi::c_double = 0.;
    pub static mut Uele: ::core::ffi::c_double = 0.;
    pub static mut Uele0: ::core::ffi::c_double = 0.;
    pub static mut Uele1: ::core::ffi::c_double = 0.;
    pub static mut Ukc: ::core::ffi::c_double = 0.;
    pub static mut Uvdw: ::core::ffi::c_double = 0.;
    pub static mut Uch: ::core::ffi::c_double = 0.;
    pub static mut UH_dc: ::core::ffi::c_double = 0.;
    pub static mut Uxc0_dc: ::core::ffi::c_double = 0.;
    pub static mut GP: ::core::ffi::c_double = 0.;
    pub static mut GT: ::core::ffi::c_double = 0.;
    pub static mut T: ::core::ffi::c_double = 0.;
    pub static mut Weight: ::core::ffi::c_double = 0.;
    pub static mut Uele_IS0: ::core::ffi::c_double = 0.;
    pub static mut Uele_OS1: ::core::ffi::c_double = 0.;
    pub static mut Uxc0: ::core::ffi::c_double = 0.;
    pub static mut Uxc1: ::core::ffi::c_double = 0.;
    pub static mut Uele_OS0: ::core::ffi::c_double = 0.;
    pub static mut Uele_IS1: ::core::ffi::c_double = 0.;
    pub static mut Uhub: ::core::ffi::c_double = 0.;
    pub static mut UH0: ::core::ffi::c_double = 0.;
    pub static mut Ucs: ::core::ffi::c_double = 0.;
    pub static mut Uef: ::core::ffi::c_double = 0.;
    pub static mut Ukin: ::core::ffi::c_double = 0.;
    pub static mut Unl: ::core::ffi::c_double = 0.;
    pub static mut Una: ::core::ffi::c_double = 0.;
    pub static mut Uzs: ::core::ffi::c_double = 0.;
    pub static mut Uzo: ::core::ffi::c_double = 0.;
    pub static mut UvdW: ::core::ffi::c_double = 0.;
    pub static mut Ucore: ::core::ffi::c_double = 0.;
    pub static mut UH1: ::core::ffi::c_double = 0.;
    pub static mut UH2: ::core::ffi::c_double = 0.;
    pub static mut Given_Total_Charge: ::core::ffi::c_double = 0.;
    pub static mut Udc: ::core::ffi::c_double = 0.;
    pub static mut Utot: ::core::ffi::c_double = 0.;
    pub static mut Uxc: ::core::ffi::c_double = 0.;
    pub static mut Ucc: ::core::ffi::c_double = 0.;
    pub static mut Calc_Total_Charge: ::core::ffi::c_double = 0.;
    pub static mut Uatom: ::core::ffi::c_double = 0.;
    pub static mut Ucoh: ::core::ffi::c_double = 0.;
    pub static mut Min_Mixing_weight: ::core::ffi::c_double = 0.;
    pub static mut Max_Mixing_weight: ::core::ffi::c_double = 0.;
    pub static mut Max_Mixing_weight2: ::core::ffi::c_double = 0.;
    pub static mut Mixing_weight: ::core::ffi::c_double = 0.;
    pub static mut Kerker_factor: ::core::ffi::c_double = 0.;
    pub static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double = 0.;
    pub static mut Gdiis_Mixing: ::core::ffi::c_double = 0.;
    pub static mut VNA_reduce_ratio: ::core::ffi::c_double = 0.;
    pub static mut system_charge: ::core::ffi::c_double = 0.;
    pub static mut Total_Num_Electrons: ::core::ffi::c_double = 0.;
    pub static mut Total_SpinSx: ::core::ffi::c_double = 0.;
    pub static mut Total_SpinSz: ::core::ffi::c_double = 0.;
    pub static mut Total_SpinS: ::core::ffi::c_double = 0.;
    pub static mut Total_SpinSy: ::core::ffi::c_double = 0.;
    pub static mut Total_OrbitalMoment: ::core::ffi::c_double = 0.;
    pub static mut Total_OrbitalMomentx: ::core::ffi::c_double = 0.;
    pub static mut Total_OrbitalMomenty: ::core::ffi::c_double = 0.;
    pub static mut Total_OrbitalMomentz: ::core::ffi::c_double = 0.;
    pub static mut Total_SpinAngle1: ::core::ffi::c_double = 0.;
    pub static mut Total_SpinAngle0: ::core::ffi::c_double = 0.;
    pub static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double = 0.;
    pub static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double = 0.;
    pub static mut ScaleSize: ::core::ffi::c_double = 0.;
    pub static mut Pin: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut Ptot: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut LastBoxCenterX: ::core::ffi::c_double = 0.;
    pub static mut LastBoxCenterY: ::core::ffi::c_double = 0.;
    pub static mut LastBoxCenterZ: ::core::ffi::c_double = 0.;
    pub static mut Vol: ::core::ffi::c_double = 0.;
    pub static mut Vol1: ::core::ffi::c_double = 0.;
    pub static mut Vol2: ::core::ffi::c_double = 0.;
    pub static mut Vol3: ::core::ffi::c_double = 0.;
    pub static mut W: ::core::ffi::c_double = 0.;
    pub static mut NormRD: [::core::ffi::c_double; 5] = [0.; 5];
    pub static mut SCF_Criterion: ::core::ffi::c_double = 0.;
    pub static mut History_Uele: [::core::ffi::c_double; 5] = [0.; 5];
    pub static mut BestNormRD: ::core::ffi::c_double = 0.;
    pub static mut Grid_Ecut: ::core::ffi::c_double = 0.;
    pub static mut Finite_Elements_Ecut: ::core::ffi::c_double = 0.;
    pub static mut rcut_FEB: ::core::ffi::c_double = 0.;
    pub static mut PAO_Nkmax: ::core::ffi::c_double = 0.;
    pub static mut orbitalOpt_criterion: ::core::ffi::c_double = 0.;
    pub static mut MD_Opt_criterion: ::core::ffi::c_double = 0.;
    pub static mut orbitalOpt_SD_step: ::core::ffi::c_double = 0.;
    pub static mut MD_EvsLattice_Step: ::core::ffi::c_double = 0.;
    pub static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double = 0.;
    pub static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double = 0.;
    pub static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3] = [0; 3];
    pub static mut MD_OutABC: ::core::ffi::c_int = 0;
    pub static mut X_Center_Coordinate: ::core::ffi::c_double = 0.;
    pub static mut Y_Center_Coordinate: ::core::ffi::c_double = 0.;
    pub static mut Z_Center_Coordinate: ::core::ffi::c_double = 0.;
    pub static mut Comp2Real: [[[dcomplex; 31]; 31]; 15] =
        [[[dcomplex { r: 0., i: 0. }; 31]; 31]; 15];
    pub static mut TempScale: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut RatScale: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut Temp: ::core::ffi::c_double = 0.;
    pub static mut IntScale: [::core::ffi::c_int; 30] = [0; 30];
    pub static mut NumScale: [::core::ffi::c_int; 30] = [0; 30];
    pub static mut NH_R: ::core::ffi::c_double = 0.;
    pub static mut NH_nzeta: ::core::ffi::c_double = 0.;
    pub static mut NH_czeta: ::core::ffi::c_double = 0.;
    pub static mut TempQ: ::core::ffi::c_double = 0.;
    pub static mut GivenTemp: ::core::ffi::c_double = 0.;
    pub static mut NH_Ham: ::core::ffi::c_double = 0.;
    pub static mut PresW: ::core::ffi::c_double = 0.;
    pub static mut TempTol: ::core::ffi::c_double = 0.;
    pub static mut NPT_WV_F0: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut LatticeRestriction: ::core::ffi::c_int = 0;
    pub static mut num_AtGr: ::core::ffi::c_int = 0;
    pub static mut AtomGr: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut atnum_AtGr: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Temp_AtGr: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut FricFac: ::core::ffi::c_double = 0.;
    pub static mut RandomF: ::core::ffi::c_double = 0.;
    pub static mut GB_switch: ::core::ffi::c_int = 0;
    pub static mut q1_GB: ::core::ffi::c_double = 0.;
    pub static mut q2_GB: ::core::ffi::c_double = 0.;
    pub static mut q3_GB: ::core::ffi::c_double = 0.;
    pub static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int = 0;
    pub static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int = 0;
    pub static mut alloc_first: [::core::ffi::c_int; 50] = [0; 50];
    pub static mut Last_TNumGrid: ::core::ffi::c_int = 0;
    pub static mut Scf_RestartToFile: ::core::ffi::c_int = 0;
    pub static mut Band_disp_switch: ::core::ffi::c_int = 0;
    pub static mut Use_of_Collinear_Restart: ::core::ffi::c_int = 0;
    pub static mut Scf_RestartFromFile: ::core::ffi::c_int = 0;
    pub static mut GeoOpt_RestartFromFile: ::core::ffi::c_int = 0;
    pub static mut OutData_bin_flag: ::core::ffi::c_int = 0;
    pub static mut LNO_flag: ::core::ffi::c_int = 0;
    pub static mut LNOs_Num_predefined_flag: ::core::ffi::c_int = 0;
    pub static mut coordinates_unit: ::core::ffi::c_int = 0;
    pub static mut unitvector_unit: ::core::ffi::c_int = 0;
    pub static mut Size_Total_Matrix: ::core::ffi::c_int = 0;
    pub static mut SP_PEV: ::core::ffi::c_int = 0;
    pub static mut EKC_core_size_max: ::core::ffi::c_int = 0;
    pub static mut specified_system: ::core::ffi::c_int = 0;
    pub static mut MO_fileout: ::core::ffi::c_int = 0;
    pub static mut num_HOMOs: ::core::ffi::c_int = 0;
    pub static mut num_LUMOs: ::core::ffi::c_int = 0;
    pub static mut Cluster_HOMO: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut MO_Nkpoint: ::core::ffi::c_int = 0;
    pub static mut ML_flag: ::core::ffi::c_int = 0;
    pub static mut ForceConsistency_flag: ::core::ffi::c_int = 0;
    pub static mut force_flag: ::core::ffi::c_int = 0;
    pub static mut MD_cellopt_flag: ::core::ffi::c_int = 0;
    pub static mut StressConsistency_flag: ::core::ffi::c_int = 0;
    pub static mut cellopt_switch: ::core::ffi::c_int = 0;
    pub static mut scf_stress_flag: ::core::ffi::c_int = 0;
    pub static mut stress_flag: ::core::ffi::c_int = 0;
    pub static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int = 0;
    pub static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int = 0;
    pub static mut CntOrb_fileout: ::core::ffi::c_int = 0;
    pub static mut Num_CntOrb_Atoms: ::core::ffi::c_int = 0;
    pub static mut num_non_eq_kpt: ::core::ffi::c_int = 0;
    pub static mut way_of_kpoint: ::core::ffi::c_int = 0;
    pub static mut pop_anal_aow_flag: ::core::ffi::c_int = 0;
    pub static mut scf_dclno_threading: ::core::ffi::c_int = 0;
    pub static mut OneD_Grid: ::core::ffi::c_int = 0;
    pub static mut remake_headfile: ::core::ffi::c_int = 0;
    pub static mut Ngrid2: ::core::ffi::c_int = 0;
    pub static mut Ngrid1: ::core::ffi::c_int = 0;
    pub static mut Ngrid3: ::core::ffi::c_int = 0;
    pub static mut Ngrid2_FE: ::core::ffi::c_int = 0;
    pub static mut Ngrid1_FE: ::core::ffi::c_int = 0;
    pub static mut Ngrid3_FE: ::core::ffi::c_int = 0;
    pub static mut Kspace_grid1: ::core::ffi::c_int = 0;
    pub static mut Kspace_grid2: ::core::ffi::c_int = 0;
    pub static mut Kspace_grid3: ::core::ffi::c_int = 0;
    pub static mut TNumGrid: ::core::ffi::c_int = 0;
    pub static mut DFTSCF_loop: ::core::ffi::c_int = 0;
    pub static mut Ngrid_NormK: ::core::ffi::c_int = 0;
    pub static mut SCF_RENZOKU: ::core::ffi::c_int = 0;
    pub static mut Mixing_switch: ::core::ffi::c_int = 0;
    pub static mut MD_IterNumber: ::core::ffi::c_int = 0;
    pub static mut MD_Current_Iter: ::core::ffi::c_int = 0;
    pub static mut Av_num: ::core::ffi::c_int = 0;
    pub static mut T_switch: ::core::ffi::c_int = 0;
    pub static mut IS_switch: ::core::ffi::c_int = 0;
    pub static mut MD_Init_Velocity: ::core::ffi::c_int = 0;
    pub static mut Correct_Position_flag: ::core::ffi::c_int = 0;
    pub static mut rlmax_IS: ::core::ffi::c_int = 0;
    pub static mut XC_switch: ::core::ffi::c_int = 0;
    pub static mut PCC_switch: ::core::ffi::c_int = 0;
    pub static mut SpinP_switch: ::core::ffi::c_int = 0;
    pub static mut SpinP_switch_RestartFiles: ::core::ffi::c_int = 0;
    pub static mut SpeciesNum: ::core::ffi::c_int = 0;
    pub static mut real_SpeciesNum: ::core::ffi::c_int = 0;
    pub static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int = 0;
    pub static mut Hub_U_switch: ::core::ffi::c_int = 0;
    pub static mut Hub_U_occupation: ::core::ffi::c_int = 0;
    pub static mut SO_switch: ::core::ffi::c_int = 0;
    pub static mut MPI_tunedgrid_flag: ::core::ffi::c_int = 0;
    pub static mut Voronoi_Charge_flag: ::core::ffi::c_int = 0;
    pub static mut Voronoi_OrbM_flag: ::core::ffi::c_int = 0;
    pub static mut Constraint_NCS_switch: ::core::ffi::c_int = 0;
    pub static mut openmp_threads_eq_procs: ::core::ffi::c_int = 0;
    pub static mut openmp_threads_num: ::core::ffi::c_int = 0;
    pub static mut Zeeman_NCS_switch: ::core::ffi::c_int = 0;
    pub static mut Zeeman_NCO_switch: ::core::ffi::c_int = 0;
    pub static mut Polarization_ABC_flag: ::core::ffi::c_int = 0;
    pub static mut Calc_ABC_flag: ::core::ffi::c_int = 0;
    pub static mut global_T_knum: ::core::ffi::c_int = 0;
    pub static mut atomnum: ::core::ffi::c_int = 0;
    pub static mut rlmax: ::core::ffi::c_int = 0;
    pub static mut POLES: ::core::ffi::c_int = 0;
    pub static mut Solver: ::core::ffi::c_int = 0;
    pub static mut dste_flag: ::core::ffi::c_int = 0;
    pub static mut Ngrid_fixed_flag: ::core::ffi::c_int = 0;
    pub static mut scf_eigen_lib_flag: ::core::ffi::c_int = 0;
    pub static mut KrylovH_order: ::core::ffi::c_int = 0;
    pub static mut KrylovS_order: ::core::ffi::c_int = 0;
    pub static mut recalc_EM: ::core::ffi::c_int = 0;
    pub static mut EKC_invS_flag: ::core::ffi::c_int = 0;
    pub static mut EC_Sub_Dim: ::core::ffi::c_int = 0;
    pub static mut Energy_Decomposition_flag: ::core::ffi::c_int = 0;
    pub static mut EKC_Exact_invS_flag: ::core::ffi::c_int = 0;
    pub static mut EKC_expand_core_flag: ::core::ffi::c_int = 0;
    pub static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int = 0;
    pub static mut MD_switch: ::core::ffi::c_int = 0;
    pub static mut PeriodicGamma_flag: ::core::ffi::c_int = 0;
    pub static mut Exc0_correction_flag: ::core::ffi::c_int = 0;
    pub static mut Max_FNAN: ::core::ffi::c_int = 0;
    pub static mut Max_FSNAN: ::core::ffi::c_int = 0;
    pub static mut Max_GridN_Atom: ::core::ffi::c_int = 0;
    pub static mut Max_NumOLG: ::core::ffi::c_int = 0;
    pub static mut Max_OneD_Grids: ::core::ffi::c_int = 0;
    pub static mut Max_Nd: ::core::ffi::c_int = 0;
    pub static mut CellNN_flag: ::core::ffi::c_int = 0;
    pub static mut Max_TGN_EH0: ::core::ffi::c_int = 0;
    pub static mut NN_B_AB2CA_S: ::core::ffi::c_int = 0;
    pub static mut NN_B_AB2CA_R: ::core::ffi::c_int = 0;
    pub static mut NN_B_CA2CB_S: ::core::ffi::c_int = 0;
    pub static mut NN_B_CA2CB_R: ::core::ffi::c_int = 0;
    pub static mut NN_A2B_S: ::core::ffi::c_int = 0;
    pub static mut NN_A2B_R: ::core::ffi::c_int = 0;
    pub static mut NN_B2C_S: ::core::ffi::c_int = 0;
    pub static mut NN_B2C_R: ::core::ffi::c_int = 0;
    pub static mut NN_B2D_S: ::core::ffi::c_int = 0;
    pub static mut NN_B2D_R: ::core::ffi::c_int = 0;
    pub static mut List_YOUSO: [::core::ffi::c_int; 60] = [0; 60];
    pub static mut PreNum: ::core::ffi::c_int = 0;
    pub static mut TempNum: ::core::ffi::c_int = 0;
    pub static mut TCpyCell: ::core::ffi::c_int = 0;
    pub static mut CpyCell: ::core::ffi::c_int = 0;
    pub static mut Runtest_flag: ::core::ffi::c_int = 0;
    pub static mut level_stdout: ::core::ffi::c_int = 0;
    pub static mut level_fileout: ::core::ffi::c_int = 0;
    pub static mut HS_fileout: ::core::ffi::c_int = 0;
    pub static mut Num_Mixing_pDM: ::core::ffi::c_int = 0;
    pub static mut memoryusage_fileout: ::core::ffi::c_int = 0;
    pub static mut monitoring_memory_usage: ::core::ffi::c_int = 0;
    pub static mut Pulay_SCF: ::core::ffi::c_int = 0;
    pub static mut Pulay_SCF_original: ::core::ffi::c_int = 0;
    pub static mut EveryPulay_SCF: ::core::ffi::c_int = 0;
    pub static mut SCF_Control_Temp: ::core::ffi::c_int = 0;
    pub static mut Cnt_switch: ::core::ffi::c_int = 0;
    pub static mut RCnt_switch: ::core::ffi::c_int = 0;
    pub static mut SICnt_switch: ::core::ffi::c_int = 0;
    pub static mut ACnt_switch: ::core::ffi::c_int = 0;
    pub static mut SCnt_switch: ::core::ffi::c_int = 0;
    pub static mut E_Field_switch: ::core::ffi::c_int = 0;
    pub static mut Simple_InitCnt: [::core::ffi::c_int; 10] = [0; 10];
    pub static mut MD_Opt_OK: ::core::ffi::c_int = 0;
    pub static mut orbitalOpt_SCF: ::core::ffi::c_int = 0;
    pub static mut orbitalOpt_MD: ::core::ffi::c_int = 0;
    pub static mut orbitalOpt_per_MDIter: ::core::ffi::c_int = 0;
    pub static mut orbitalOpt_StartPulay: ::core::ffi::c_int = 0;
    pub static mut OrbOpt_OptMethod: ::core::ffi::c_int = 0;
    pub static mut orbitalOpt_History: ::core::ffi::c_int = 0;
    pub static mut orbitalOpt_Force_Skip: ::core::ffi::c_int = 0;
    pub static mut Initial_Hessian_flag: ::core::ffi::c_int = 0;
    pub static mut NOHS_L: ::core::ffi::c_int = 0;
    pub static mut NOHS_C: ::core::ffi::c_int = 0;
    pub static mut ProExpn_VNA: ::core::ffi::c_int = 0;
    pub static mut BufferL_ProVNA: ::core::ffi::c_int = 0;
    pub static mut M_GDIIS_HISTORY: ::core::ffi::c_int = 0;
    pub static mut OptStartDIIS: ::core::ffi::c_int = 0;
    pub static mut OptEveryDIIS: ::core::ffi::c_int = 0;
    pub static mut Extrapolated_Charge_History: ::core::ffi::c_int = 0;
    pub static mut orderN_Kgrid: ::core::ffi::c_int = 0;
    pub static mut FT_files_save: ::core::ffi::c_int = 0;
    pub static mut FT_files_read: ::core::ffi::c_int = 0;
    pub static mut neb_type_switch: ::core::ffi::c_int = 0;
    pub static mut NEB_Num_Images: ::core::ffi::c_int = 0;
    pub static mut NEB_Spring_Const: ::core::ffi::c_double = 0.;
    pub static mut Min_Grid_Index: [::core::ffi::c_int; 4] = [0; 4];
    pub static mut Max_Grid_Index: [::core::ffi::c_int; 4] = [0; 4];
    pub static mut Min_Grid_Index_D: [::core::ffi::c_int; 4] = [0; 4];
    pub static mut Max_Grid_Index_D: [::core::ffi::c_int; 4] = [0; 4];
    pub static mut SO_factor_flag: ::core::ffi::c_int = 0;
    pub static mut Num_Leb_Grid: ::core::ffi::c_int = 0;
    pub static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4] = [[0; 4]; 4];
    pub static mut empty_occupation_flag: ::core::ffi::c_int = 0;
    pub static mut empty_occupation_num: ::core::ffi::c_int = 0;
    pub static mut empty_states_flag: ::core::ffi::c_int = 0;
    pub static mut empty_states_atom: ::core::ffi::c_int = 0;
    pub static mut empty_states_orbitals_sidx: ::core::ffi::c_int = 0;
    pub static mut empty_states_orbitals_num: ::core::ffi::c_int = 0;
    pub static mut CompTime: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut filename: [::core::ffi::c_char; 500] = [0; 500];
    pub static mut filepath: [::core::ffi::c_char; 500] = [0; 500];
    pub static mut command: [::core::ffi::c_char; 500] = [0; 500];
    pub static mut ref_diff_charge_filename: [::core::ffi::c_char; 500] = [0; 500];
    pub static mut restart_filename: [::core::ffi::c_char; 500] = [0; 500];
    pub static mut DFT_DATA_PATH: [::core::ffi::c_char; 500] = [0; 500];
    pub static mut Oopt_NormD: [::core::ffi::c_double; 10] = [0.; 10];
    pub static mut bias_weight: ::core::ffi::c_double = 0.;
    pub static mut Past_Utot: [::core::ffi::c_double; 10] = [0.; 10];
    pub static mut Past_Norm: [::core::ffi::c_double; 10] = [0.; 10];
    pub static mut Max_Force: ::core::ffi::c_double = 0.;
    pub static mut GridVol: ::core::ffi::c_double = 0.;
    pub static mut W_OrthoNorm: ::core::ffi::c_double = 0.;
    pub static mut SD_scaling: ::core::ffi::c_double = 0.;
    pub static mut SD_scaling_user: ::core::ffi::c_double = 0.;
    pub static mut Constraint_NCS_V: ::core::ffi::c_double = 0.;
    pub static mut Mag_Field_Spin: ::core::ffi::c_double = 0.;
    pub static mut Mag_Field_Orbital: ::core::ffi::c_double = 0.;
    pub static mut scf_fixed_origin: [::core::ffi::c_double; 4] = [0.; 4];
    pub static mut F_Vxc_flag: ::core::ffi::c_int = 0;
    pub static mut F_dVHart_flag: ::core::ffi::c_int = 0;
    pub static mut F_VNA_flag: ::core::ffi::c_int = 0;
    pub static mut F_NL_flag: ::core::ffi::c_int = 0;
    pub static mut F_Kin_flag: ::core::ffi::c_int = 0;
    pub static mut F_VEF_flag: ::core::ffi::c_int = 0;
    pub static mut F_CH_flag: ::core::ffi::c_int = 0;
    pub static mut F_U_flag: ::core::ffi::c_int = 0;
    pub static mut F_dftD_flag: ::core::ffi::c_int = 0;
    pub static mut CWF_fileout_flag: ::core::ffi::c_int = 0;
    pub static mut CWF_fileout_Num: ::core::ffi::c_int = 0;
    pub static mut CWF_Dis_vs_H: ::core::ffi::c_int = 0;
    pub static mut TNum_CWFs: ::core::ffi::c_int = 0;
    pub static mut CWF_Kgrid1: ::core::ffi::c_int = 0;
    pub static mut CWF_Kgrid2: ::core::ffi::c_int = 0;
    pub static mut CWF_Kgrid3: ::core::ffi::c_int = 0;
    pub static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3] = [0; 3];
    pub static mut Num_KS_states_CWF: ::core::ffi::c_int = 0;
    pub static mut TNum_PAOs: ::core::ffi::c_int = 0;
    pub static mut TNum_PAOs2: ::core::ffi::c_int = 0;
    pub static mut CWF_Calc: ::core::ffi::c_int = 0;
    pub static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int = 0;
    pub static mut CWF_Guiding_Orbital: ::core::ffi::c_int = 0;
    pub static mut CWF_Energy_Decomposition: ::core::ffi::c_int = 0;
    pub static mut CWF_WindowF_switch: ::core::ffi::c_int = 0;
    pub static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut cwf2w90_output_flag: ::core::ffi::c_int = 0;
    pub static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4] = [0.; 4];
    pub static mut COHP_calc_flag: ::core::ffi::c_int = 0;
    pub static mut COHP_num_pairs: ::core::ffi::c_int = 0;
    pub static mut COHP_AtomA: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut COHP_AtomB: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut COHP_CellB1: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut COHP_CellB2: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut COHP_CellB3: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut LNAO_calc_flag: ::core::ffi::c_int = 0;
    pub static mut LNAO_num: ::core::ffi::c_int = 0;
    pub static mut LNAO_Atoms: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNBO_calc_flag: ::core::ffi::c_int = 0;
    pub static mut LNBO_num: ::core::ffi::c_int = 0;
    pub static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut core_hole_state_flag: ::core::ffi::c_int = 0;
    pub static mut Core_Hole_Atom: ::core::ffi::c_int = 0;
    pub static mut Core_Hole_J: ::core::ffi::c_int = 0;
    pub static mut scf_coulomb_cutoff: ::core::ffi::c_int = 0;
    pub static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int = 0;
    pub static mut Core_Hole_Orbital: [::core::ffi::c_char; 40] = [0; 40];
    pub static mut base_core_hole_penalty_value: ::core::ffi::c_double = 0.;
    pub static mut core_hole_state_ev: ::core::ffi::c_double = 0.;
    pub static mut Shortest_CellVec: ::core::ffi::c_double = 0.;
    pub static mut xanes_gs_file: [::core::ffi::c_char; 500] = [0; 500];
    pub static mut xanes_gs_fileout: ::core::ffi::c_int = 0;
    pub static mut xanes_calc: ::core::ffi::c_int = 0;
    pub static mut HOMO_XANES: [::core::ffi::c_int; 2] = [0; 2];
    pub static mut ChemP_XANES: [::core::ffi::c_double; 2] = [0.; 2];
    pub static mut xanes_energy_range: ::core::ffi::c_double = 0.;
    pub static mut xmcd_calc: ::core::ffi::c_int = 0;
    pub static mut cal_partial_charge: ::core::ffi::c_int = 0;
    pub static mut ene_win_partial_charge: ::core::ffi::c_double = 0.;
    pub static mut Band_Nkpath: ::core::ffi::c_int = 0;
    pub static mut Band_kPathUnit: ::core::ffi::c_int = 0;
    pub static mut Band_UnitCell: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    pub static mut Band_N_perpath: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut Band_kname: *mut *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_char>() as *mut *mut *mut ::core::ffi::c_char;
    pub static mut DosGauss_fileout: ::core::ffi::c_int = 0;
    pub static mut Dos_fileout: ::core::ffi::c_int = 0;
    pub static mut DosGauss_Num_Mesh: ::core::ffi::c_int = 0;
    pub static mut DosGauss_Width: ::core::ffi::c_double = 0.;
    pub static mut Dos_Erange: [::core::ffi::c_double; 2] = [0.; 2];
    pub static mut Dos_Kgrid: [::core::ffi::c_int; 3] = [0; 3];
    pub static mut fermisurfer_output: ::core::ffi::c_int = 0;
    pub static mut E_Field: [::core::ffi::c_double; 3] = [0.; 3];
    pub static mut ON2_Npoles: ::core::ffi::c_int = 0;
    pub static mut ON2_Npoles_f: ::core::ffi::c_int = 0;
    pub static mut ON2_zp: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut ON2_Rp: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut ON2_zp_f: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut ON2_Rp_f: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut ON2_method: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ON2_method_f: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Matomnum_EGAC: ::core::ffi::c_int = 0;
    pub static mut EGAC_Rp_f: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut EGAC_Rp: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut EGAC_zp_f: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut EGAC_zp: *mut dcomplex = ::core::ptr::null::<dcomplex>() as *mut dcomplex;
    pub static mut EGAC_method: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut EGAC_method_f: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut EGAC_Num: ::core::ffi::c_int = 0;
    pub static mut EGAC_Npoles: ::core::ffi::c_int = 0;
    pub static mut EGAC_Npoles_f: ::core::ffi::c_int = 0;
    pub static mut EGAC_Npoles_CF: ::core::ffi::c_int = 0;
    pub static mut EGAC_Npoles_new: ::core::ffi::c_int = 0;
    pub static mut EGAC_Npoles_near: ::core::ffi::c_int = 0;
    pub static mut EGAC_Top: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut EGAC_End: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut M2G_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut L2L_ONAN: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut G2M_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_int>() as *mut *mut *mut ::core::ffi::c_int;
    pub static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int = 0;
    pub static mut Num_GA_EGAC: ::core::ffi::c_int = 0;
    pub static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int = 0;
    pub static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int = 0;
    pub static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int = 0;
    pub static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int = 0;
    pub static mut dim_GD_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut dim_IA_EGAC: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Max_dim_GD_EGAC: ::core::ffi::c_int = 0;
    pub static mut Max_dim_GA_EGAC: ::core::ffi::c_int = 0;
    pub static mut Max_ONAN: ::core::ffi::c_int = 0;
    pub static mut DIIS_History_EGAC: ::core::ffi::c_int = 0;
    pub static mut AC_flag_EGAC: ::core::ffi::c_int = 0;
    pub static mut scf_GF_EGAC: ::core::ffi::c_int = 0;
    pub static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut GD_EGAC: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    pub static mut GA_EGAC: *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut dcomplex>() as *mut *mut *mut *mut dcomplex;
    pub static mut Sigma_EGAC: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    pub static mut fGD_EGAC: *mut *mut dcomplex =
        ::core::ptr::null::<*mut dcomplex>() as *mut *mut dcomplex;
    pub static mut MPI_spawn_flag: ::core::ffi::c_int = 0;
    pub static mut MPI_spawn_stream: *mut FILE = ::core::ptr::null::<FILE>() as *mut FILE;
    pub static mut Wannier_Func_Calc: ::core::ffi::c_int = 0;
    pub static mut Wannier_Func_Num: ::core::ffi::c_int = 0;
    pub static mut Wannier_Outer_Window_Bottom: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Outer_Window_Top: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Inner_Window_Bottom: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Inner_Window_Top: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Initial_Guess: ::core::ffi::c_int = 0;
    pub static mut Wannier_unit: ::core::ffi::c_int = 0;
    pub static mut Wannier_Num_Kinds_Projectors: ::core::ffi::c_int = 0;
    pub static mut Num_Wannier_Template_Projectors: ::core::ffi::c_int = 0;
    pub static mut Wannier_grid2: ::core::ffi::c_int = 0;
    pub static mut Wannier_grid1: ::core::ffi::c_int = 0;
    pub static mut Wannier_grid3: ::core::ffi::c_int = 0;
    pub static mut Wannier_MaxShells: ::core::ffi::c_int = 0;
    pub static mut Wannier_Minimizing_Max_Steps: ::core::ffi::c_int = 0;
    pub static mut Wannier_ProSpeName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut Wannier_ProName: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut Wannier_Guide: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Wannier_Pos: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Wannier_Num_Pro: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Wannier_ProName2Num: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int = 0;
    pub static mut Wannier_Draw_MLWF: ::core::ffi::c_int = 0;
    pub static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3] = [0; 3];
    pub static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Dis_SCF_Max_Steps: ::core::ffi::c_int = 0;
    pub static mut Wannier_Min_Scheme: ::core::ffi::c_int = 0;
    pub static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int = 0;
    pub static mut Wannier_Min_StepLength: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double = 0.;
    pub static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int = 0;
    pub static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int = 0;
    pub static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int = 0;
    pub static mut Wannier_Output_kmesh: ::core::ffi::c_int = 0;
    pub static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int = 0;
    pub static mut Wannier_Euler_Rotation_Angle: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Wannier_RotMat_for_Real_Func: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut Wannier_Select_Matrix: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Wannier_Projector_Hybridize_Matrix: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut CWF_disentangling_Erange_Bottom: ::core::ffi::c_double = 0.;
    pub static mut CWF_disentangling_Erange_Top: ::core::ffi::c_double = 0.;
    pub static mut CWF_disentangling_smearing_kBT0: ::core::ffi::c_double = 0.;
    pub static mut CWF_disentangling_smearing_kBT1: ::core::ffi::c_double = 0.;
    pub static mut CWF_disentangling_smearing_bound: ::core::ffi::c_double = 0.;
    pub static mut Wannier90_fileout: ::core::ffi::c_int = 0;
    pub static mut Wannier90_CWF_fileout: ::core::ffi::c_int = 0;
    pub static mut Nrank_Rec_Coulomb: ::core::ffi::c_int = 0;
    pub static mut Ng1_Rec_Coulomb: ::core::ffi::c_int = 0;
    pub static mut xmax_Rec_Coulomb: ::core::ffi::c_double = 0.;
    pub static mut xmin_Rec_Coulomb: ::core::ffi::c_double = 0.;
    pub static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut SVals_Coulomb: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut slater_ratio: ::core::ffi::c_double = 0.;
    pub static mut Hub_Type: ::core::ffi::c_int = 0;
    pub static mut Yukawa_on: ::core::ffi::c_int = 0;
    pub static mut dc_Type: ::core::ffi::c_int = 0;
    pub static mut Nmul: ::core::ffi::c_int = 0;
    pub static mut U: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut J: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut Slater_F0: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut Slater_F2: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut Slater_F4: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut Slater_F6: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut B_l: [::core::ffi::c_int; 30] = [0; 30];
    pub static mut B_mul: [::core::ffi::c_int; 30] = [0; 30];
    pub static mut B_spe: [::core::ffi::c_int; 30] = [0; 30];
    pub static mut B_cut: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut lambda: [::core::ffi::c_double; 30] = [0.; 30];
    pub static mut NPROCS_ID1_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Comm_World1_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut NPROCS_WD1_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Comm_World_StartID1_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut MPI_CommWD1_DCLNO: *mut MPI_Comm =
        ::core::ptr::null::<MPI_Comm>() as *mut MPI_Comm;
    pub static mut myworld1_DCLNO: ::core::ffi::c_int = 0;
    pub static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int = 0;
    pub static mut NPROCS_ID2_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Comm_World2_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut NPROCS_WD2_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Comm_World_StartID2_DCLNO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut MPI_CommWD2_DCLNO: *mut MPI_Comm =
        ::core::ptr::null::<MPI_Comm>() as *mut MPI_Comm;
    pub static mut myworld2_DCLNO: ::core::ffi::c_int = 0;
    pub static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int = 0;
    pub static mut NBO_switch: ::core::ffi::c_int = 0;
    pub static mut NAO_only: ::core::ffi::c_int = 0;
    pub static mut Num_NBO_FCenter: ::core::ffi::c_int = 0;
    pub static mut NBO_FCenter: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_NHOs: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Total_Num_NHO: ::core::ffi::c_int = 0;
    pub static mut Total_Num_NBO: ::core::ffi::c_int = 0;
    pub static mut NHO_fileout: ::core::ffi::c_int = 0;
    pub static mut NBO_fileout: ::core::ffi::c_int = 0;
    pub static mut NBO_SmallCell_Switch: ::core::ffi::c_int = 0;
    pub static mut NAO_Occ_or_Ryd: ::core::ffi::c_double = 0.;
    pub static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut NAO_ene_level: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut NBO_SmallCellFrac: [[::core::ffi::c_double; 3]; 4] = [[0.; 3]; 4];
    pub static mut NAO_Nkpoint: ::core::ffi::c_int = 0;
    pub static mut NAO_kpoint: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut rlmax_EC_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut EKC_core_size_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut F_TopMAN_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_TopMAN_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_G2M_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_G2M_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_M2G_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_M2G_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut MatomnumF_NAO: ::core::ffi::c_int = 0;
    pub static mut MatomnumS_NAO: ::core::ffi::c_int = 0;
    pub static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut G2ID: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Species_Top: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Species_End: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_Snd_Num: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_Snd_Num_WK: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_Snd_Num: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_Rcv_Num: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_Rcv_Num_WK: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_Rcv_Num: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Snd_DS_NL_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Snd_HFS_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Rcv_HFS_Size: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_TopMAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_TopMAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut F_G2M: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut S_G2M: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Snd_MAN: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Snd_GAN: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Rcv_GAN: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Pro_Snd_GAtom: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Pro_Snd_MAtom: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Pro_Snd_LAtom: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Pro_Snd_LAtom2: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Num_Snd_Grid_A2B: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_Grid_A2B: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Index_Snd_Grid_A2B: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Num_Snd_Grid_B2C: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_Grid_B2C: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Index_Snd_Grid_B2C: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Rcv_Grid_B2C: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Num_Snd_Grid_B2D: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_Grid_B2D: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Index_Snd_Grid_B2D: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Rcv_Grid_B2D: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Num_Snd_Grid_B_AB2CA: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_Grid_B_AB2CA: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Snd_Grid_B_AB2C: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Snd_Grid_B_CA2CB: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_Grid_B_AB2C: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Num_Rcv_Grid_B_CA2CB: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Index_Snd_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Snd_Grid_B_AB2C: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Rcv_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Rcv_Grid_B_AB2C: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Snd_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut Index_Rcv_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null::<*mut ::core::ffi::c_int>() as *mut *mut ::core::ffi::c_int;
    pub static mut ID_NN_B_AB2CA_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ID_NN_B_AB2CA_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B_AB2CA_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B_AB2CA_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ID_NN_B_CA2CB_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ID_NN_B_CA2CB_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B_CA2CB_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B_CA2CB_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ID_NN_B2C_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ID_NN_B2C_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B2C_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B2C_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ID_NN_B2D_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut ID_NN_B2D_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B2D_S: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut GP_B2D_R: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut time_per_atom: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut orderN_FNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut orderN_SNAN: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut Matomnum: ::core::ffi::c_int = 0;
    pub static mut MatomnumF: ::core::ffi::c_int = 0;
    pub static mut Max_Matomnum: ::core::ffi::c_int = 0;
    pub static mut MatomnumS: ::core::ffi::c_int = 0;
    pub static mut MSpeciesNum: ::core::ffi::c_int = 0;
    pub static mut Num_Procs2: ::core::ffi::c_int = 0;
    pub static mut Num_Procs: ::core::ffi::c_int = 0;
    pub static mut My_NumGrid1: ::core::ffi::c_int = 0;
    pub static mut Num_Cells0: ::core::ffi::c_int = 0;
    pub static mut FNAN2_Grid: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int = 0;
    pub static mut My_NGrid1_Poisson: ::core::ffi::c_int = 0;
    pub static mut My_NGrid2_Poisson: ::core::ffi::c_int = 0;
    pub static mut My_NumGridB_CA: ::core::ffi::c_int = 0;
    pub static mut My_NumGridB_AB: ::core::ffi::c_int = 0;
    pub static mut My_NumGridB_CB: ::core::ffi::c_int = 0;
    pub static mut My_Max_NumGridB: ::core::ffi::c_int = 0;
    pub static mut My_NumGridC: ::core::ffi::c_int = 0;
    pub static mut My_NumGridD: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Snd_Grid_B_AB2CA: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Rcv_Grid_B_AB2CA: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Snd_Grid_B_AB2C: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Rcv_Grid_B_AB2C: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Snd_Grid_B_CA2CB: ::core::ffi::c_int = 0;
    pub static mut Max_Num_Rcv_Grid_B_CA2CB: ::core::ffi::c_int = 0;
    pub static mut ESM_wall_switch: ::core::ffi::c_int = 0;
    pub static mut ESM_switch: ::core::ffi::c_int = 0;
    pub static mut ESM_direction: ::core::ffi::c_int = 0;
    pub static mut iESM: [::core::ffi::c_int; 4] = [0; 4];
    pub static mut V_ESM: ::core::ffi::c_double = 0.;
    pub static mut ESM_wall_position: ::core::ffi::c_double = 0.;
    pub static mut ESM_wall_height: ::core::ffi::c_double = 0.;
    pub static mut ESM_buffer_range: ::core::ffi::c_double = 0.;
    pub static mut Arti_Force: ::core::ffi::c_int = 0;
    pub static mut Arti_Grad: ::core::ffi::c_double = 0.;
    pub static mut dftD_switch: ::core::ffi::c_int = 0;
    pub static mut unit_dftD: ::core::ffi::c_int = 0;
    pub static mut maxn_dftD: ::core::ffi::c_int = 0;
    pub static mut rcut_dftD: ::core::ffi::c_double = 0.;
    pub static mut beta_dftD: ::core::ffi::c_double = 0.;
    pub static mut scal6_dftD: ::core::ffi::c_double = 0.;
    pub static mut C6_dftD: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut RvdW_dftD: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut C6ij_dftD: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut Rsum_dftD: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut n2_DFT_D: ::core::ffi::c_int = 0;
    pub static mut n1_DFT_D: ::core::ffi::c_int = 0;
    pub static mut n3_DFT_D: ::core::ffi::c_int = 0;
    pub static mut DFTD_IntDir1: ::core::ffi::c_int = 0;
    pub static mut DFTD_IntDir2: ::core::ffi::c_int = 0;
    pub static mut DFTD_IntDir3: ::core::ffi::c_int = 0;
    pub static mut version_dftD: ::core::ffi::c_int = 0;
    pub static mut DFTD3_damp_dftD: ::core::ffi::c_int = 0;
    pub static mut k1_dftD: ::core::ffi::c_double = 0.;
    pub static mut k2_dftD: ::core::ffi::c_double = 0.;
    pub static mut k3_dftD: ::core::ffi::c_double = 0.;
    pub static mut s6_dftD: ::core::ffi::c_double = 0.;
    pub static mut s8_dftD: ::core::ffi::c_double = 0.;
    pub static mut sr6_dftD: ::core::ffi::c_double = 0.;
    pub static mut sr8_dftD: ::core::ffi::c_double = 0.;
    pub static mut alp6_dftD: ::core::ffi::c_double = 0.;
    pub static mut alp8_dftD: ::core::ffi::c_double = 0.;
    pub static mut r0ab_dftD: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut a1_dftD: ::core::ffi::c_double = 0.;
    pub static mut a2_dftD: ::core::ffi::c_double = 0.;
    pub static mut r2r4_dftD: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut r2r4ab_dftD: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut cncut_dftD: ::core::ffi::c_double = 0.;
    pub static mut n1_CN_DFT_D: ::core::ffi::c_int = 0;
    pub static mut n2_CN_DFT_D: ::core::ffi::c_int = 0;
    pub static mut n3_CN_DFT_D: ::core::ffi::c_int = 0;
    pub static mut maxcn_dftD: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut C6ab_dftD: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut rcov_dftD: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut rcovab_dftD: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut unfold_abc: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut unfold_origin: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    pub static mut unfold_mapN2n: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut unfold_lbound: ::core::ffi::c_double = 0.;
    pub static mut unfold_ubound: ::core::ffi::c_double = 0.;
    pub static mut unfold_electronic_band: ::core::ffi::c_int = 0;
    pub static mut unfold_Nkpoint: ::core::ffi::c_int = 0;
    pub static mut unfold_nkpts: ::core::ffi::c_int = 0;
    pub static mut unfold_kpoint: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut ::core::ffi::c_double>() as *mut *mut ::core::ffi::c_double;
    pub static mut unfold_kpoint_name: *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut ::core::ffi::c_char>() as *mut *mut ::core::ffi::c_char;
    pub static mut UnfoldBand_path_flag: ::core::ffi::c_int = 0;
    pub static mut UnfoldBand_Nkpath: ::core::ffi::c_int = 0;
    pub static mut UnfoldBand_N_perpath: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    pub static mut UnfoldBand_kpath: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
    pub static mut UnfoldBand_kname: *mut *mut *mut ::core::ffi::c_char =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_char>() as *mut *mut *mut ::core::ffi::c_char;
    pub static mut flag_unfold_origin: ::core::ffi::c_int = 0;
    pub static mut nblk: ::core::ffi::c_int = 0;
    pub static mut np_rows: ::core::ffi::c_int = 0;
    pub static mut np_cols: ::core::ffi::c_int = 0;
    pub static mut na_rows: ::core::ffi::c_int = 0;
    pub static mut na_cols: ::core::ffi::c_int = 0;
    pub static mut na_rows_max: ::core::ffi::c_int = 0;
    pub static mut na_cols_max: ::core::ffi::c_int = 0;
    pub static mut my_prow: ::core::ffi::c_int = 0;
    pub static mut my_pcol: ::core::ffi::c_int = 0;
    pub static mut bhandle2: ::core::ffi::c_int = 0;
    pub static mut bhandle1: ::core::ffi::c_int = 0;
    pub static mut ictxt1: ::core::ffi::c_int = 0;
    pub static mut ictxt2: ::core::ffi::c_int = 0;
    pub static mut descC: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descS: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descH: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut nblk2: ::core::ffi::c_int = 0;
    pub static mut np_cols2: ::core::ffi::c_int = 0;
    pub static mut na_rows2: ::core::ffi::c_int = 0;
    pub static mut na_cols2: ::core::ffi::c_int = 0;
    pub static mut na_rows_max2: ::core::ffi::c_int = 0;
    pub static mut na_cols_max2: ::core::ffi::c_int = 0;
    pub static mut np_rows2: ::core::ffi::c_int = 0;
    pub static mut my_prow2: ::core::ffi::c_int = 0;
    pub static mut my_pcol2: ::core::ffi::c_int = 0;
    pub static mut bhandle1_2: ::core::ffi::c_int = 0;
    pub static mut bhandle2_2: ::core::ffi::c_int = 0;
    pub static mut ictxt1_2: ::core::ffi::c_int = 0;
    pub static mut ictxt2_2: ::core::ffi::c_int = 0;
    pub static mut descS2: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descH2: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut descC2: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut nblk_CWF1: ::core::ffi::c_int = 0;
    pub static mut np_rows_CWF1: ::core::ffi::c_int = 0;
    pub static mut np_cols_CWF1: ::core::ffi::c_int = 0;
    pub static mut na_rows_CWF1: ::core::ffi::c_int = 0;
    pub static mut na_cols_CWF1: ::core::ffi::c_int = 0;
    pub static mut na_rows_max_CWF1: ::core::ffi::c_int = 0;
    pub static mut na_cols_max_CWF1: ::core::ffi::c_int = 0;
    pub static mut my_prow_CWF1: ::core::ffi::c_int = 0;
    pub static mut my_pcol_CWF1: ::core::ffi::c_int = 0;
    pub static mut bhandle1_CWF1: ::core::ffi::c_int = 0;
    pub static mut bhandle2_CWF1: ::core::ffi::c_int = 0;
    pub static mut ictxt1_CWF1: ::core::ffi::c_int = 0;
    pub static mut ictxt2_CWF1: ::core::ffi::c_int = 0;
    pub static mut desc_CWF1: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut nblk_CWF2: ::core::ffi::c_int = 0;
    pub static mut np_rows_CWF2: ::core::ffi::c_int = 0;
    pub static mut np_cols_CWF2: ::core::ffi::c_int = 0;
    pub static mut na_rows_CWF2: ::core::ffi::c_int = 0;
    pub static mut na_cols_CWF2: ::core::ffi::c_int = 0;
    pub static mut na_rows_max_CWF2: ::core::ffi::c_int = 0;
    pub static mut na_cols_max_CWF2: ::core::ffi::c_int = 0;
    pub static mut my_prow_CWF2: ::core::ffi::c_int = 0;
    pub static mut my_pcol_CWF2: ::core::ffi::c_int = 0;
    pub static mut bhandle1_CWF2: ::core::ffi::c_int = 0;
    pub static mut bhandle2_CWF2: ::core::ffi::c_int = 0;
    pub static mut ictxt1_CWF2: ::core::ffi::c_int = 0;
    pub static mut ictxt2_CWF2: ::core::ffi::c_int = 0;
    pub static mut desc_CWF2: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut nblk_CWF3: ::core::ffi::c_int = 0;
    pub static mut np_rows_CWF3: ::core::ffi::c_int = 0;
    pub static mut np_cols_CWF3: ::core::ffi::c_int = 0;
    pub static mut na_rows_CWF3: ::core::ffi::c_int = 0;
    pub static mut na_cols_CWF3: ::core::ffi::c_int = 0;
    pub static mut na_rows_max_CWF3: ::core::ffi::c_int = 0;
    pub static mut na_cols_max_CWF3: ::core::ffi::c_int = 0;
    pub static mut my_prow_CWF3: ::core::ffi::c_int = 0;
    pub static mut my_pcol_CWF3: ::core::ffi::c_int = 0;
    pub static mut ictxt2_CWF3: ::core::ffi::c_int = 0;
    pub static mut bhandle2_CWF3: ::core::ffi::c_int = 0;
    pub static mut ictxt1_CWF3: ::core::ffi::c_int = 0;
    pub static mut bhandle1_CWF3: ::core::ffi::c_int = 0;
    pub static mut desc_CWF3: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut nblk_CWF4: ::core::ffi::c_int = 0;
    pub static mut np_rows_CWF4: ::core::ffi::c_int = 0;
    pub static mut np_cols_CWF4: ::core::ffi::c_int = 0;
    pub static mut na_rows_CWF4: ::core::ffi::c_int = 0;
    pub static mut na_cols_CWF4: ::core::ffi::c_int = 0;
    pub static mut na_rows_max_CWF4: ::core::ffi::c_int = 0;
    pub static mut na_cols_max_CWF4: ::core::ffi::c_int = 0;
    pub static mut my_prow_CWF4: ::core::ffi::c_int = 0;
    pub static mut my_pcol_CWF4: ::core::ffi::c_int = 0;
    pub static mut bhandle1_CWF4: ::core::ffi::c_int = 0;
    pub static mut ictxt1_CWF4: ::core::ffi::c_int = 0;
    pub static mut ictxt2_CWF4: ::core::ffi::c_int = 0;
    pub static mut bhandle2_CWF4: ::core::ffi::c_int = 0;
    pub static mut desc_CWF4: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut na_rows_max_CWF5: ::core::ffi::c_int = 0;
    pub static mut np_rows_CWF5: ::core::ffi::c_int = 0;
    pub static mut np_cols_CWF5: ::core::ffi::c_int = 0;
    pub static mut na_rows_CWF5: ::core::ffi::c_int = 0;
    pub static mut na_cols_CWF5: ::core::ffi::c_int = 0;
    pub static mut na_cols_max_CWF5: ::core::ffi::c_int = 0;
    pub static mut nblk_CWF5: ::core::ffi::c_int = 0;
    pub static mut my_prow_CWF5: ::core::ffi::c_int = 0;
    pub static mut my_pcol_CWF5: ::core::ffi::c_int = 0;
    pub static mut bhandle1_CWF5: ::core::ffi::c_int = 0;
    pub static mut bhandle2_CWF5: ::core::ffi::c_int = 0;
    pub static mut ictxt1_CWF5: ::core::ffi::c_int = 0;
    pub static mut ictxt2_CWF5: ::core::ffi::c_int = 0;
    pub static mut desc_CWF5: [::core::ffi::c_int; 9] = [0; 9];
    pub static mut scf_convergence_flag: ::core::ffi::c_int = 0;
    pub static mut Global_Cnt_kind: ::core::ffi::c_int = 0;
    pub static mut CDDF_on: ::core::ffi::c_int = 0;
    pub static mut CDDF_freq_grid_number: ::core::ffi::c_int = 0;
    pub static mut CDDF_max_unoccupied_state: ::core::ffi::c_int = 0;
    pub static mut CDDF_Kspace_grid1: ::core::ffi::c_int = 0;
    pub static mut CDDF_Kspace_grid3: ::core::ffi::c_int = 0;
    pub static mut CDDF_Kspace_grid2: ::core::ffi::c_int = 0;
    pub static mut CDDF_FWHM: ::core::ffi::c_double = 0.;
    pub static mut CDDF_AddMaxE: ::core::ffi::c_double = 0.;
    pub static mut CDDF_max_eV: ::core::ffi::c_double = 0.;
    pub static mut CDDF_min_eV: ::core::ffi::c_double = 0.;
    pub static mut CDDF_analysis: ::core::ffi::c_int = 0;
    pub static mut CDDF_analysis_energy: ::core::ffi::c_double = 0.;
    pub static mut CDDF_analysis_cutoff: ::core::ffi::c_double = 0.;
    pub static mut CDDF_Shift_ChemP: ::core::ffi::c_double = 0.;
    pub static mut CDDF_approach: ::core::ffi::c_int = 0;
    pub static mut CDDF_printk: ::core::ffi::c_int = 0;
    pub static mut OLPpox: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLPpoy: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLPpoz: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLP_all: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLPpox_all: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLPpoy_all: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut OLPpoz_all: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut MME_allorb: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    pub static mut g_exx: *mut EXX_t = ::core::ptr::null::<EXX_t>() as *mut EXX_t;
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
#[repr(C)]
pub struct EXX_Struct {
    _private: [u8; 0],
}

pub const MPI_DOUBLE: MPI_Datatype = (&raw mut CGlobals::ompi_mpi_double).cast();
