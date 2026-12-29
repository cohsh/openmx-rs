// Original source: source/jx.c.
// /**********************************************************************
//
// jx.c:
//
// This program code calculates spin-spin interaction
// coupling constant J between the selected two atoms
//
// Log of jx.c:
//    30/Aug/2003  Released by Myung Joon Han (supervised by Prof. J. Yu)
//     7/Dec/2003  Modified by Taisuke Ozaki
//    03/Mar/2011  Modified by Fumiyuki Ishii for MPI
//    02/May/2018  Modified by Asako Terasawa for blas
//    10/Jul/2019  Modified by Asako Terasawa for jx.config etc.
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn exit(__status: ::core::ffi::c_int) -> !;

    fn MPI_Abort(comm: MPI_Comm, errorcode: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn read_scfout(argv: *mut *mut ::core::ffi::c_char);
    fn LNO_alloc(comm1: MPI_Comm);
    fn LNO_free(comm1: MPI_Comm);
    fn LNO_Col_Diag(comm1: MPI_Comm) -> ::core::ffi::c_double;
    fn LNO_occ_trns_mat(comm1: MPI_Comm);
    fn Jij_cluster(argc: ::core::ffi::c_int, argv: *mut *mut ::core::ffi::c_char, comm1: MPI_Comm);
    fn Jij_band_psum(comm1: MPI_Comm);
    fn Jij_band_indiv(comm1: MPI_Comm);
    fn dtime(t: *mut ::core::ffi::c_double);
    fn read_jx_config(
        file: *mut ::core::ffi::c_char,
        Solver: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type MPI_Comm = *mut ompi_communicator_t;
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
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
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

pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub unsafe fn main(
    mut argc: ::core::ffi::c_int,
    mut argv: *mut *mut ::core::ffi::c_char,
) -> ::core::ffi::c_int {
    let mut comm1: MPI_Comm = ::core::ptr::null_mut::<ompi_communicator_t>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut ID1: ::core::ffi::c_int = 0;
    let mut arpo: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut flag_cell: ::core::ffi::c_int = 0;
    let mut TStime: ::core::ffi::c_double = 0.;
    let mut TEtime: ::core::ffi::c_double = 0.;
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Init(&raw mut argc, &raw mut argv);
    comm1 = MPI_COMM_WORLD;
    MPI_Comm_size(comm1, &raw mut numprocs);
    MPI_Comm_rank(comm1, &raw mut myid);
    dtime(&raw mut TStime);
    CGlobals::total_mem = 0.0f64;
    if myid == Host_ID {
        'port_c_scope_9278: {
            printf(
                b"\n********************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"********************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b" jx: code for calculating an effective exchange coupling constant J \n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b" Copyright (C), 2003, Myung Joon Han, Jaejun Yu, and Taisuke Ozaki \n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"                2019-2026, Asako Terasawa and Taisuke Ozaki \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" This is free software, and you are welcome to         \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b" redistribute it under the constitution of the GNU-GPL.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"********************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(
                b"********************************************************************\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    if argc <= 1 as ::core::ffi::c_int {
        'port_c_scope_9226: {
            if myid == 0 as ::core::ffi::c_int {
                printf(
                    b"\n  scfout file is not found.\n\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else if argc <= 2 as ::core::ffi::c_int {
        'port_c_scope_9229: {
            if myid == 0 as ::core::ffi::c_int {
                printf(
                    b"\n  config file is not found.\n\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    read_scfout(argv);
    MPI_Barrier(comm1);
    CGlobals::filename_jxconfig = *argv.offset(2 as ::core::ffi::c_int as isize);
    read_jx_config(CGlobals::filename_jxconfig, CGlobals::Solver);
    MPI_Barrier(comm1);
    if CGlobals::flag_LNO == 1 as ::core::ffi::c_int && CGlobals::Solver == 3 as ::core::ffi::c_int
    {
        'port_c_scope_9131: {
            if myid == Host_ID {
                'port_c_scope_9166: {
                    printf(
                        b"\n flag_LNO = 1: Localized natural orbital representation\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"   lambda = %f\n\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::LNO_Occ_Cutoff,
                    );
                }
            }
            LNO_alloc(comm1);
            LNO_Col_Diag(comm1);
            LNO_occ_trns_mat(comm1);
        }
    } else if CGlobals::flag_LNO == 1 as ::core::ffi::c_int {
        'port_c_scope_9134: {
            printf(
                b"\n WARNING: LNO representation is not supported in cluster calculations.\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Recursion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"Cluster\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"Band\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"NEGF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"DC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[5 as ::core::ffi::c_int as usize] =
        b"GDC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[6 as ::core::ffi::c_int as usize] =
        b"Cluster2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    if myid == Host_ID {
        'port_c_scope_9020: {
            printf(
                b"\n Previous eigenvalue solver = %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                s_vec[(CGlobals::Solver - 1 as ::core::ffi::c_int) as usize],
            );
            printf(
                b" atomnum                    = %i\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::atomnum,
            );
            printf(
                b" ChemP                      = %15.12f (Hartree)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::ChemP,
            );
            printf(
                b" E_Temp                     = %15.12f (K)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::E_Temp,
            );
        }
    }
    MPI_Barrier(comm1);
    if CGlobals::Solver == 2 as ::core::ffi::c_int || CGlobals::Solver == 7 as ::core::ffi::c_int {
        'port_c_scope_8850: {
            Jij_cluster(argc, argv, comm1);
        }
    } else if CGlobals::Solver == 3 as ::core::ffi::c_int {
        'port_c_scope_8853: {
            if myid == Host_ID {
                'port_c_scope_8910: {
                    printf(
                        b"\n Jij calculation for a periodic structure\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"   Number of k-grids: %i %i %i \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize],
                        CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize],
                        CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize],
                    );
                    if CGlobals::num_Kgrid[0 as ::core::ffi::c_int as usize]
                        <= 0 as ::core::ffi::c_int
                        || CGlobals::num_Kgrid[1 as ::core::ffi::c_int as usize]
                            <= 0 as ::core::ffi::c_int
                        || CGlobals::num_Kgrid[2 as ::core::ffi::c_int as usize]
                            <= 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_8915: {
                            printf(
                                b"\n   ERROR: invalid number of k-grids\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            MPI_Abort(comm1, 0 as ::core::ffi::c_int);
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            if CGlobals::flag_periodic_sum == 1 as ::core::ffi::c_int {
                'port_c_scope_8857: {
                    if myid == Host_ID {
                        'port_c_scope_8895: {
                            printf(
                                b"   flag_periodic_sum = 1: summation of couplings between periodic images of sites i and j \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    Jij_band_psum(comm1);
                }
            } else {
                'port_c_scope_8858: {
                    if myid == Host_ID {
                        'port_c_scope_8867: {
                            printf(
                                b"   flag_periodic_sum = 0: coupling between site i at cell 0 and site j at cell R \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"     Number of poles of Fermi-Dirac continued fraction (PRB.75.035123): %i\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                CGlobals::num_poles,
                            );
                        }
                    }
                    Jij_band_indiv(comm1);
                }
            }
        }
    }
    MPI_Barrier(comm1);
    dtime(&raw mut TEtime);
    if myid == Host_ID {
        'port_c_scope_8810: {
            printf(
                b"\n Elapsed time = %lf (s)\0" as *const u8 as *const ::core::ffi::c_char,
                TEtime - TStime,
            );
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    MPI_Barrier(comm1);
    if CGlobals::flag_LNO == 1 as ::core::ffi::c_int && CGlobals::Solver == 3 as ::core::ffi::c_int
    {
        'port_c_scope_8786: {
            LNO_free(comm1);
        }
    }
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{dcomplex, ompi_predefined_communicator_t};
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Catomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Latomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ratomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Valence_Electrons: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_NumOrbs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHks: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_core: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut version: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut order_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cc_vec: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpo: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPmo: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment_background: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_mat: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut filename_scfout: *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut filename_jxconfig: *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut flag_periodic_sum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut flag_minimal: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_poles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut num_ij_total: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_ij_bunch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut id_atom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut id_cell: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut flag_LNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut total_mem: ::core::ffi::c_double;
    }
}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_request_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
