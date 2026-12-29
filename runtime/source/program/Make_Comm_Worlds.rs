// Original source: source/Make_Comm_Worlds.c.
// /**********************************************************************
//   Make_Comm_Worlds.c:
//
//    Make_Comm_Worlds.c is a subroutine to make new COMM worlds.
//
//   Log of Make_Comm_Worlds.c:
//
//      16/Dec/2006  Released by T.Ozaki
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
    fn MPI_Comm_create(
        comm: MPI_Comm,
        group: MPI_Group,
        newcomm: *mut MPI_Comm,
    ) -> ::core::ffi::c_int;
    fn MPI_Comm_group(comm: MPI_Comm, group: *mut MPI_Group) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn MPI_Group_free(group: *mut MPI_Group) -> ::core::ffi::c_int;
    fn MPI_Group_incl(
        group: MPI_Group,
        n: ::core::ffi::c_int,
        ranks: *const ::core::ffi::c_int,
        newgroup: *mut MPI_Group,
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
#[no_mangle]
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
    let mut is: ::core::ffi::c_int = 0;
    let mut ie: ::core::ffi::c_int = 0;
    let mut ID0: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut myid1: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut avnum: ::core::ffi::c_double = 0.;
    let mut new_ranks: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut new_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
    let mut old_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
    if Num_Comm_World <= numprocs0 {
        'port_c_scope_7182: {
            'port_c_scope_7280: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_7547: {
                        is = (numprocs0 as ::core::ffi::c_long * i as ::core::ffi::c_long
                            / Num_Comm_World as ::core::ffi::c_long)
                            as ::core::ffi::c_int;
                        ie = (numprocs0 as ::core::ffi::c_long
                            * (i + 1 as ::core::ffi::c_int) as ::core::ffi::c_long
                            / Num_Comm_World as ::core::ffi::c_long)
                            as ::core::ffi::c_int;
                        if is <= myid0 && myid0 < ie {
                            'port_c_scope_7552: {
                                numprocs1 = ie - is;
                                *myworld1 = i;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_7281: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_7415: {
                        is = (numprocs0 as ::core::ffi::c_long * i as ::core::ffi::c_long
                            / Num_Comm_World as ::core::ffi::c_long)
                            as ::core::ffi::c_int;
                        ie = (numprocs0 as ::core::ffi::c_long
                            * (i + 1 as ::core::ffi::c_int) as ::core::ffi::c_long
                            / Num_Comm_World as ::core::ffi::c_long)
                            as ::core::ffi::c_int;
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_7419: {
                            ID0 = 0 as ::core::ffi::c_int;
                            while ID0 < numprocs0 {
                                'port_c_scope_7433: {
                                    if is <= ID0 && ID0 < ie {
                                        'port_c_scope_7436: {
                                            *NPROCS1_ID.offset(ID0 as isize) = ie - is;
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
            'port_c_scope_7282: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_7286: {
                        new_ranks = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(*NPROCS1_WD.offset(i as isize) as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_7288: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *NPROCS1_WD.offset(i as isize) {
                                'port_c_scope_7358: {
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
                        MPI_Group_free(&raw mut new_group);
                        MPI_Group_free(&raw mut old_group);
                        free(new_ranks as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
        }
    } else {
        'port_c_scope_7183: {
            numprocs1 = numprocs0;
            *myworld1 = 0 as ::core::ffi::c_int;
            'port_c_scope_7186: {
                ID0 = 0 as ::core::ffi::c_int;
                while ID0 < numprocs0 {
                    'port_c_scope_7243: {
                        *NPROCS1_ID.offset(ID0 as isize) = numprocs0;
                        *Comm_World1.offset(ID0 as isize) = 0 as ::core::ffi::c_int;
                    }
                    ID0 += 1;
                }
            }
            'port_c_scope_7187: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_7214: {
                        *Comm_World_StartID.offset(i as isize) = 0 as ::core::ffi::c_int;
                        *NPROCS1_WD.offset(i as isize) = numprocs0;
                    }
                    i += 1;
                }
            }
            'port_c_scope_7188: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_7192: {
                        let fresh0 = &raw mut *MPI_CommWD.offset(i as isize);
                        *fresh0 = MPI_Curret_Comm_WD;
                    }
                    i += 1;
                }
            }
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Make_Comm_Worlds2(
    mut MPI_Curret_Comm_WD: MPI_Comm,
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut Num_Comm_World: ::core::ffi::c_int,
    mut myworld1: *mut ::core::ffi::c_int,
    mut MPI_CommWD: *mut MPI_Comm,
    mut Comm_World1: *mut ::core::ffi::c_int,
    mut NPROCS1_WD: *mut ::core::ffi::c_int,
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
        'port_c_scope_7651: {
            'port_c_scope_7685: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_7866: {
                        *NPROCS1_WD.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_7686: {
                ID0 = 0 as ::core::ffi::c_int;
                while ID0 < numprocs0 {
                    'port_c_scope_7817: {
                        i = ID0 % Num_Comm_World;
                        if myid0 == ID0 {
                            *myworld1 = i;
                        }
                        let fresh1 = &raw mut *NPROCS1_WD.offset(i as isize);
                        *fresh1 += 1;
                        *Comm_World1.offset(ID0 as isize) = i;
                    }
                    ID0 += 1;
                }
            }
            'port_c_scope_7687: {
                i = 0 as ::core::ffi::c_int;
                while i < Num_Comm_World {
                    'port_c_scope_7691: {
                        new_ranks = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(*NPROCS1_WD.offset(i as isize) as size_t),
                        ) as *mut ::core::ffi::c_int;
                        num = 0 as ::core::ffi::c_int;
                        'port_c_scope_7694: {
                            ID0 = 0 as ::core::ffi::c_int;
                            while ID0 < numprocs0 {
                                'port_c_scope_7754: {
                                    if *Comm_World1.offset(ID0 as isize) == i {
                                        'port_c_scope_7757: {
                                            *new_ranks.offset(num as isize) = ID0;
                                            num += 1;
                                        }
                                    }
                                }
                                ID0 += 1;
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
                        MPI_Group_free(&raw mut new_group);
                        free(new_ranks as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
        }
    } else {
        'port_c_scope_7652: {
            printf(
                b"Make_Comm_Worlds2 was called under invalid condition.\n \0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"myid0=%2d Num_Comm_World=%2d numprocs0=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                myid0,
                Num_Comm_World,
                numprocs0,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Make_Comm_Worlds3(
    mut MPI_Curret_Comm_WD: MPI_Comm,
    mut myid0: ::core::ffi::c_int,
    mut numprocs0: ::core::ffi::c_int,
    mut new_numprocs0: ::core::ffi::c_int,
    mut MPI_New_Comm_WD: *mut MPI_Comm,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut new_ranks: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut new_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
    let mut old_group: MPI_Group = ::core::ptr::null_mut::<ompi_group_t>();
    if numprocs0 < new_numprocs0 {
        'port_c_scope_7986: {
            if myid0 == 0 as ::core::ffi::c_int {
                'port_c_scope_7998: {
                    printf(
                        b"In Make_Comm_Worlds3, the required procs exceeds the current procs.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    new_ranks = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(new_numprocs0 as size_t),
    ) as *mut ::core::ffi::c_int;
    'port_c_scope_7905: {
        i = 0 as ::core::ffi::c_int;
        while i < new_numprocs0 {
            *new_ranks.offset(i as isize) = i;
            i += 1;
        }
    }
    MPI_Comm_group(MPI_Curret_Comm_WD, &raw mut old_group);
    MPI_Group_incl(
        old_group,
        new_numprocs0,
        new_ranks as *const ::core::ffi::c_int,
        &raw mut new_group,
    );
    MPI_Comm_create(MPI_Curret_Comm_WD, new_group, MPI_New_Comm_WD);
    MPI_Group_free(&raw mut new_group);
    free(new_ranks as *mut ::core::ffi::c_void);
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {}

#[repr(C)]
pub struct ompi_communicator_t {
    _private: [u8; 0],
}
#[repr(C)]
pub struct ompi_group_t {
    _private: [u8; 0],
}
