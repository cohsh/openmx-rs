// Original source: source/mpi_multi_world.c.
#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    fn free(__ptr: *mut ::core::ffi::c_void);

    fn MPI_Comm_create(
        comm: MPI_Comm,
        group: MPI_Group,
        newcomm: *mut MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_group(comm: MPI_Comm, group: *mut MPI_Group) -> ::core::ffi::c_int;
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Group_incl(
        group: MPI_Group,
        n: ::core::ffi::c_int,
        ranks: *const ::core::ffi::c_int,
        newgroup: *mut MPI_Group,
    ) -> ::core::ffi::c_int;
    fn MPI_Init(
        argc: *mut ::core::ffi::c_int,
        argv: *mut *mut *mut ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type MPI_Comm = *mut ompi_communicator_t;
pub type MPI_Group = *mut ompi_group_t;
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
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut numprocs0: ::core::ffi::c_int = 0;
    let mut myid0: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut Num_Comm_World1: ::core::ffi::c_int = 0;
    let mut myworld0: ::core::ffi::c_int = 0;
    let mut myworld1: ::core::ffi::c_int = 0;
    let mut NPROCS_ID1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut NPROCS_WD1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World1: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Comm_World_StartID1: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut MPI_CommWD1: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
    MPI_Init(&raw mut argc, &raw mut argv);
    MPI_Comm_size(MPI_COMM_WORLD, &raw mut numprocs0);
    MPI_Comm_rank(MPI_COMM_WORLD, &raw mut myid0);
    myworld0 = 0 as ::core::ffi::c_int;
    Num_Comm_World1 = 1 as ::core::ffi::c_int;
    NPROCS_ID1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    Comm_World1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    NPROCS_WD1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut ::core::ffi::c_int;
    Comm_World_StartID1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut ::core::ffi::c_int;
    MPI_CommWD1 = malloc(
        (::core::mem::size_of::<MPI_Comm>() as size_t).wrapping_mul(Num_Comm_World1 as size_t),
    ) as *mut MPI_Comm;
    Make_Comm_Worlds(
        MPI_COMM_WORLD,
        myid0,
        numprocs0,
        Num_Comm_World1,
        &raw mut myworld1,
        MPI_CommWD1,
        NPROCS_ID1,
        Comm_World1,
        NPROCS_WD1,
        Comm_World_StartID1,
    );
    MPI_Comm_size(*MPI_CommWD1.offset(myworld1 as isize), &raw mut numprocs1);
    MPI_Comm_rank(*MPI_CommWD1.offset(myworld1 as isize), &raw mut myid1);
    printf(
        b"numprocs0=%2d myid0=%2d myworld1=%2d numprocs1=%2d myid1=%2d\n\0" as *const u8
            as *const ::core::ffi::c_char,
        numprocs0,
        myid0,
        myworld1,
        numprocs1,
        myid1,
    );
    'port_c_scope_9209: {
        let mut numprocs2: ::core::ffi::c_int = 0;
        let mut myid2: ::core::ffi::c_int = 0;
        let mut myworld2: ::core::ffi::c_int = 0;
        let mut NPROCS_ID2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut NPROCS_WD2: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut Comm_World2: *mut ::core::ffi::c_int =
            ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut Comm_World_StartID2: *mut ::core::ffi::c_int =
            ::core::ptr::null_mut::<::core::ffi::c_int>();
        let mut MPI_CommWD2: *mut MPI_Comm = ::core::ptr::null_mut::<MPI_Comm>();
        let mut Num_Comm_World2: ::core::ffi::c_int = 0;
        Num_Comm_World2 = 2 as ::core::ffi::c_int;
        NPROCS_ID2 = malloc(
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(numprocs1 as size_t),
        ) as *mut ::core::ffi::c_int;
        Comm_World2 = malloc(
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(numprocs1 as size_t),
        ) as *mut ::core::ffi::c_int;
        NPROCS_WD2 = malloc(
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(Num_Comm_World2 as size_t),
        ) as *mut ::core::ffi::c_int;
        Comm_World_StartID2 = malloc(
            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                .wrapping_mul(Num_Comm_World2 as size_t),
        ) as *mut ::core::ffi::c_int;
        MPI_CommWD2 = malloc(
            (::core::mem::size_of::<MPI_Comm>() as size_t).wrapping_mul(Num_Comm_World2 as size_t),
        ) as *mut MPI_Comm;
        Make_Comm_Worlds(
            *MPI_CommWD1.offset(myworld1 as isize),
            myid1,
            numprocs1,
            Num_Comm_World2,
            &raw mut myworld2,
            MPI_CommWD2,
            NPROCS_ID2,
            Comm_World2,
            NPROCS_WD2,
            Comm_World_StartID2,
        );
        MPI_Comm_size(*MPI_CommWD2.offset(myworld2 as isize), &raw mut numprocs2);
        MPI_Comm_rank(*MPI_CommWD2.offset(myworld2 as isize), &raw mut myid2);
        printf(
            b"numprocs0=%2d myid0=%2d myworld1=%2d numprocs1=%2d myid1=%2d myworld2=%2d numprocs2=%2d myid2=%2d \n\0"
                as *const u8 as *const ::core::ffi::c_char,
            numprocs0,
            myid0,
            myworld1,
            numprocs1,
            myid1,
            myworld2,
            numprocs2,
            myid2,
        );
        free(NPROCS_ID2 as *mut ::core::ffi::c_void);
        free(Comm_World2 as *mut ::core::ffi::c_void);
        free(NPROCS_WD2 as *mut ::core::ffi::c_void);
        free(Comm_World_StartID2 as *mut ::core::ffi::c_void);
        free(MPI_CommWD2 as *mut ::core::ffi::c_void);
    }
    free(NPROCS_ID1 as *mut ::core::ffi::c_void);
    free(Comm_World1 as *mut ::core::ffi::c_void);
    free(NPROCS_WD1 as *mut ::core::ffi::c_void);
    free(Comm_World_StartID1 as *mut ::core::ffi::c_void);
    free(MPI_CommWD1 as *mut ::core::ffi::c_void);
    MPI_Finalize();
    return 0;
}
pub unsafe extern "C" fn Make_Comm_Worlds(
    mut MPI_Curret_Comm_WD: MPI_Comm,
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut Num_Comm_World: ::core::ffi::c_int,
    mut myworld1: *mut ::core::ffi::c_int,
    mut MPI_CommWD: *mut MPI_Comm,
    mut NPROCS1_ID: *mut ::core::ffi::c_int,
    mut Comm_World1: *mut ::core::ffi::c_int,
    mut NPROCS1_WD: *mut ::core::ffi::c_int,
    mut Comm_World_StartID: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut avnum: ::core::ffi::c_double = 0.;
    let mut new_ranks: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut new_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
    let mut old_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
    if Num_Comm_World <= numprocs0 {
        'port_c_scope_8736: {
            avnum = numprocs0 as ::core::ffi::c_double / Num_Comm_World as ::core::ffi::c_double;
            'port_c_scope_8835: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_9088: {
                        if (i as ::core::ffi::c_double * avnum + 1.0e-12f64) as ::core::ffi::c_int
                            <= myid0
                            && myid0
                                < ((i + 1 as ::core::ffi::c_int) as ::core::ffi::c_double * avnum
                                    + 1.0e-12f64)
                                    as ::core::ffi::c_int
                        {
                            'port_c_scope_9091: {
                                numprocs1 = ((i + 1 as ::core::ffi::c_int) as ::core::ffi::c_double
                                    * avnum
                                    + 1.0e-12f64)
                                    as ::core::ffi::c_int
                                    - (i as ::core::ffi::c_double * avnum + 1.0e-12f64)
                                        as ::core::ffi::c_int;
                                *myworld1 = i;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_8836: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_8957: {
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_8959: {
                            ID0 = 0 as ::core::ffi::c_int;
                            while ID0 < numprocs0 {
                                'port_c_scope_8973: {
                                    if (i as ::core::ffi::c_double * avnum + 1.0e-12f64)
                                        as ::core::ffi::c_int
                                        <= ID0
                                        && ID0
                                            < ((i + 1 as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                                * avnum
                                                + 1.0e-12f64)
                                                as ::core::ffi::c_int
                                    {
                                        'port_c_scope_8976: {
                                            *NPROCS1_ID.offset(ID0 as isize) = ((i + 1
                                                as ::core::ffi::c_int)
                                                as ::core::ffi::c_double
                                                * avnum
                                                + 1.0e-12f64)
                                                as ::core::ffi::c_int
                                                - (i as ::core::ffi::c_double * avnum + 1.0e-12f64)
                                                    as ::core::ffi::c_int;
                                            *Comm_World1.offset(ID0 as isize) = i;
                                            if num == 0 as ::core::ffi::c_int {
                                                *Comm_World_StartID.offset(i as isize) = ID0;
                                            }
                                            num += 1;
                                        }
                                    }
                                }
                                ID0 += 1;
                            }
                        }
                        *NPROCS1_WD.offset(i as isize) = num;
                    }
                    i += 1;
                }
            }
            'port_c_scope_8837: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_8841: {
                        new_ranks = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(*NPROCS1_WD.offset(i as isize) as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_8843: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *NPROCS1_WD.offset(i as isize) {
                                'port_c_scope_8900: {
                                    *new_ranks.offset(j as isize) =
                                        *Comm_World_StartID.offset(i as isize) + j;
                                }
                                j += 1;
                            }
                        }
                        MPI_Comm_group(MPI_Curret_Comm_WD, &raw mut old_group);
                        MPI_Group_incl(
                            old_group,
                            *NPROCS1_WD.offset(i as isize),
                            new_ranks as *const ::core::ffi::c_int,
                            &raw mut new_group,
                        );
                        MPI_Comm_create(
                            MPI_Curret_Comm_WD,
                            new_group,
                            MPI_CommWD.offset(i as isize) as *mut MPI_Comm,
                        );
                        free(new_ranks as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
        }
    } else {
        'port_c_scope_8737: {
            numprocs1 = numprocs0;
            *myworld1 = 0 as ::core::ffi::c_int;
            'port_c_scope_8740: {
                ID0 = 0 as ::core::ffi::c_int;
                while ID0 < numprocs0 {
                    'port_c_scope_8797: {
                        *NPROCS1_ID.offset(ID0 as isize) = numprocs0;
                        *Comm_World1.offset(ID0 as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID0 += 1;
                }
            }
            'port_c_scope_8741: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_8768: {
                        *Comm_World_StartID.offset(i as isize) = 0 as ::core::ffi::c_int;
                        *NPROCS1_WD.offset(i as isize) = numprocs0;
                    }
                    i += 1;
                }
            }
            'port_c_scope_8742: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_8746: {
                        let fresh0 = &raw mut *MPI_CommWD.offset(i as isize);
                        *fresh0 = MPI_Curret_Comm_WD;
                    }
                    i += 1;
                }
            }
        }
    };
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::ompi_predefined_communicator_t;
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_comm_world: ompi_predefined_communicator_t;
    }
}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_group_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_predefined_communicator_t {
    _private: [u8; 0],
}

pub const MPI_COMM_WORLD: MPI_Comm = (&raw mut CGlobals::ompi_mpi_comm_world).cast();
