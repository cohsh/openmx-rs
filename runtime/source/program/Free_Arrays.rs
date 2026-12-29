// Original source: source/Free_Arrays.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn GN2N_EGAC(GN: ::core::ffi::c_int, N3: *mut ::core::ffi::c_int);
    fn MPI_Comm_free(comm: *mut MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
}
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
pub type __off_t = ::core::ffi::c_long;
pub type __off64_t = ::core::ffi::c_long;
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
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
pub type MPI_Comm = *mut ompi_communicator_t;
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

#[no_mangle]
pub unsafe extern "C" fn Free_Arrays(mut wherefrom: ::core::ffi::c_int) {
    if wherefrom == 0 as ::core::ffi::c_int {
        array0();
    } else if wherefrom == 1 as ::core::ffi::c_int {
        array1();
    }
}
#[no_mangle]
pub unsafe extern "C" fn array0() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut tno: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Nc: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut so: ::core::ffi::c_int = 0;
    let mut s1: ::core::ffi::c_int = 0;
    let mut s2: ::core::ffi::c_int = 0;
    let mut q_AN: ::core::ffi::c_int = 0;
    let mut Gq_AN: ::core::ffi::c_int = 0;
    let mut Qwan: ::core::ffi::c_int = 0;
    let mut Lmax: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut ns: ::core::ffi::c_int = 0;
    let mut nc: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut fan: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut MAnum: ::core::ffi::c_int = 0;
    let mut Mh_AN: ::core::ffi::c_int = 0;
    let mut NO1: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut vsize: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::alloc_first[0 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_34857: {
            *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            'port_c_scope_34859: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_34877: {
                        if Mc_AN == 0 as ::core::ffi::c_int {
                            Gc_AN = 0 as ::core::ffi::c_int;
                        } else {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        }
                        'port_c_scope_34879: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_34905: {
                                    free(
                                        *(*CGlobals::GListTAtoms2.offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                    free(
                                        *(*CGlobals::GListTAtoms1.offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                h_AN += 1;
                            }
                        }
                        free(*CGlobals::GListTAtoms2.offset(Mc_AN as isize)
                            as *mut ::core::ffi::c_void);
                        free(*CGlobals::GListTAtoms1.offset(Mc_AN as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::GListTAtoms2 as *mut ::core::ffi::c_void);
            free(CGlobals::GListTAtoms1 as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[1 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_34849: {}
    }
    if CGlobals::alloc_first[2 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_34748: {
            'port_c_scope_34749: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_34822: {
                        free(*CGlobals::MGridListAtom.offset(Mc_AN as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::MGridListAtom as *mut ::core::ffi::c_void);
            'port_c_scope_34751: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_34793: {
                        free(*CGlobals::GridListAtom.offset(Mc_AN as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::GridListAtom as *mut ::core::ffi::c_void);
            'port_c_scope_34753: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_34764: {
                        free(*CGlobals::CellListAtom.offset(Mc_AN as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::CellListAtom as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[3 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_33405: {
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_34676: {
                    'port_c_scope_34708: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_34719: {
                                free(*CGlobals::Density_Grid.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Density_Grid as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_34677: {
                    'port_c_scope_34678: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_34689: {
                                free(*CGlobals::Density_Grid.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Density_Grid as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_34610: {
                    'port_c_scope_34642: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_34653: {
                                free(*CGlobals::Vxc_Grid.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vxc_Grid as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_34611: {
                    'port_c_scope_34612: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_34623: {
                                free(*CGlobals::Vxc_Grid.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vxc_Grid as *mut ::core::ffi::c_void);
                }
            }
            free(CGlobals::RefVxc_Grid as *mut ::core::ffi::c_void);
            free(CGlobals::dVHart_Grid as *mut ::core::ffi::c_void);
            if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int
                && CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int
                || CGlobals::scf_coulomb_cutoff_CoreHole == 1 as ::core::ffi::c_int
            {
                'port_c_scope_34568: {
                    free(CGlobals::dVHart_Periodic_Grid_B as *mut ::core::ffi::c_void);
                    free(CGlobals::Density_Periodic_Grid_B as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_34502: {
                    'port_c_scope_34534: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_34545: {
                                free(*CGlobals::Vpot_Grid.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vpot_Grid as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_34503: {
                    'port_c_scope_34504: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_34515: {
                                free(*CGlobals::Vpot_Grid.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vpot_Grid as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_34436: {
                    'port_c_scope_34468: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_34479: {
                                free(*CGlobals::Density_Grid_B.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Density_Grid_B as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_34437: {
                    'port_c_scope_34438: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_34449: {
                                free(*CGlobals::Density_Grid_B.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Density_Grid_B as *mut ::core::ffi::c_void);
                }
            }
            free(CGlobals::ADensity_Grid_B as *mut ::core::ffi::c_void);
            free(
                *CGlobals::PCCDensity_Grid_B.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(
                *CGlobals::PCCDensity_Grid_B.offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(CGlobals::PCCDensity_Grid_B as *mut ::core::ffi::c_void);
            free(CGlobals::dVHart_Grid_B as *mut ::core::ffi::c_void);
            free(CGlobals::RefVxc_Grid_B as *mut ::core::ffi::c_void);
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_34328: {
                    'port_c_scope_34360: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_34371: {
                                free(*CGlobals::Vxc_Grid_B.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vxc_Grid_B as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_34329: {
                    'port_c_scope_34330: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_34341: {
                                free(*CGlobals::Vxc_Grid_B.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vxc_Grid_B as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_34262: {
                    'port_c_scope_34294: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_34305: {
                                free(*CGlobals::Vpot_Grid_B.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vpot_Grid_B as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_34263: {
                    'port_c_scope_34264: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_34275: {
                                free(*CGlobals::Vpot_Grid_B.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vpot_Grid_B as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Mixing_switch == 7 as ::core::ffi::c_int {
                'port_c_scope_34042: {
                    let mut spinmax: ::core::ffi::c_int = 0;
                    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                        spinmax = 1 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
                        spinmax = 2 as ::core::ffi::c_int;
                    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        spinmax = 3 as ::core::ffi::c_int;
                    }
                    'port_c_scope_34045: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_34181: {
                                'port_c_scope_34182: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_34197: {
                                            free(
                                                *(*CGlobals::ReVKSk.offset(m as isize))
                                                    .offset(spin as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        spin += 1;
                                    }
                                }
                                free(*CGlobals::ReVKSk.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ReVKSk as *mut ::core::ffi::c_void);
                    'port_c_scope_34047: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] {
                            'port_c_scope_34121: {
                                'port_c_scope_34122: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin < spinmax {
                                        'port_c_scope_34137: {
                                            free(
                                                *(*CGlobals::ImVKSk.offset(m as isize))
                                                    .offset(spin as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        spin += 1;
                                    }
                                }
                                free(*CGlobals::ImVKSk.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ImVKSk as *mut ::core::ffi::c_void);
                    'port_c_scope_34049: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_34092: {
                                free(*CGlobals::Residual_ReVKSk.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::Residual_ReVKSk as *mut ::core::ffi::c_void);
                    'port_c_scope_34051: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < spinmax {
                            'port_c_scope_34062: {
                                free(*CGlobals::Residual_ImVKSk.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::Residual_ImVKSk as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::ProExpn_VNA == 0 as ::core::ffi::c_int {
                'port_c_scope_34023: {
                    free(CGlobals::VNA_Grid as *mut ::core::ffi::c_void);
                    free(CGlobals::VNA_Grid_B as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::E_Field_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_34004: {
                    free(CGlobals::VEF_Grid as *mut ::core::ffi::c_void);
                    free(CGlobals::VEF_Grid_B as *mut ::core::ffi::c_void);
                }
            }
            free(
                *CGlobals::PCCDensity_Grid_D.offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(
                *CGlobals::PCCDensity_Grid_D.offset(0 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_void,
            );
            free(CGlobals::PCCDensity_Grid_D as *mut ::core::ffi::c_void);
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_33914: {
                    'port_c_scope_33946: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_33957: {
                                free(*CGlobals::Density_Grid_D.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Density_Grid_D as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_33915: {
                    'port_c_scope_33916: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_33927: {
                                free(*CGlobals::Density_Grid_D.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Density_Grid_D as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_33848: {
                    'port_c_scope_33880: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 3 as ::core::ffi::c_int {
                            'port_c_scope_33891: {
                                free(*CGlobals::Vxc_Grid_D.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vxc_Grid_D as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_33849: {
                    'port_c_scope_33850: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_33861: {
                                free(*CGlobals::Vxc_Grid_D.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Vxc_Grid_D as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_33429: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_33766: {
                        if Mc_AN == 0 as ::core::ffi::c_int {
                            'port_c_scope_33808: {
                                Gc_AN = 0 as ::core::ffi::c_int;
                                num = 1 as ::core::ffi::c_int;
                            }
                        } else {
                            'port_c_scope_33809: {
                                Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                num = *CGlobals::GridN_Atom.offset(Gc_AN as isize);
                            }
                        }
                        'port_c_scope_33768: {
                            Nc = 0 as ::core::ffi::c_int;
                            while Nc < num {
                                'port_c_scope_33783: {
                                    free(
                                        *(*CGlobals::Orbs_Grid.offset(Mc_AN as isize))
                                            .offset(Nc as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Nc += 1;
                            }
                        }
                        free(
                            *CGlobals::Orbs_Grid.offset(Mc_AN as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::Orbs_Grid as *mut ::core::ffi::c_void);
            if CGlobals::Cnt_switch != 0 as ::core::ffi::c_int {
                'port_c_scope_33647: {
                    'port_c_scope_33648: {
                        Mc_AN = 0 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                            'port_c_scope_33659: {
                                if Mc_AN == 0 as ::core::ffi::c_int {
                                    'port_c_scope_33702: {
                                        tno = 1 as ::core::ffi::c_int;
                                        Gc_AN = 0 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_33703: {
                                        Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        tno = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                    }
                                }
                                'port_c_scope_33661: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tno {
                                        'port_c_scope_33676: {
                                            free(
                                                *(*CGlobals::COrbs_Grid.offset(Mc_AN as isize))
                                                    .offset(i as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                                free(*CGlobals::COrbs_Grid.offset(Mc_AN as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            Mc_AN += 1;
                        }
                    }
                    free(CGlobals::COrbs_Grid as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_33432: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_33443: {
                        if Mc_AN == 0 as ::core::ffi::c_int {
                            'port_c_scope_33457: {
                                free(
                                    *(*(*CGlobals::Orbs_Grid_FNAN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                );
                                free(
                                    *(*CGlobals::Orbs_Grid_FNAN
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                );
                            }
                        } else {
                            'port_c_scope_33458: {
                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                'port_c_scope_33460: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_33464: {
                                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(h_AN as isize);
                                            if *CGlobals::G2ID.offset(Gh_AN as isize) != myid {
                                                'port_c_scope_33516: {
                                                    Mh_AN = *CGlobals::F_G2M.offset(Gh_AN as isize);
                                                    Hwan = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    NO1 = *CGlobals::Spe_Total_NO
                                                        .offset(Hwan as isize);
                                                    num = *(*CGlobals::NumOLG
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        + 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_33517: {
                                                    num = 1 as ::core::ffi::c_int;
                                                }
                                            }
                                            'port_c_scope_33467: {
                                                Nc = 0 as ::core::ffi::c_int;
                                                while Nc < num {
                                                    'port_c_scope_33486: {
                                                        free(
                                                            *(*(*CGlobals::Orbs_Grid_FNAN
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(Nc as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Nc += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::Orbs_Grid_FNAN.offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        h_AN += 1;
                                    }
                                }
                            }
                        }
                        free(*CGlobals::Orbs_Grid_FNAN.offset(Mc_AN as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::Orbs_Grid_FNAN as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[4 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21665: {
            'port_c_scope_21666: {
                k = 0 as ::core::ffi::c_int;
                while k < 4 as ::core::ffi::c_int {
                    'port_c_scope_33237: {
                        'port_c_scope_33238: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_33253: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_33343: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_33344: {
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_33255: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_33274: {
                                                'port_c_scope_33275: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_33298: {
                                                            free(
                                                                *(*(*(*CGlobals::H0
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::H0.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::H0.offset(k as isize)).offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::H0.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::H0 as *mut ::core::ffi::c_void);
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_33045: {
                    'port_c_scope_33046: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 4 as ::core::ffi::c_int {
                            'port_c_scope_33057: {
                                'port_c_scope_33058: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_33073: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_33163: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_33164: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_33075: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_33094: {
                                                        'port_c_scope_33095: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_33118: {
                                                                    free(
                                                                        *(*(*(*CGlobals::CntH0.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::CntH0
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::CntH0.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(
                                    *CGlobals::CntH0.offset(k as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::CntH0 as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_21669: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                    'port_c_scope_32872: {
                        'port_c_scope_32873: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_32888: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_32978: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_32979: {
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_32890: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_32909: {
                                                'port_c_scope_32910: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_32933: {
                                                            free(
                                                                *(*(*(*CGlobals::HNL
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::HNL.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::HNL.offset(k as isize)).offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::HNL.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::HNL as *mut ::core::ffi::c_void);
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_32669: {
                    'port_c_scope_32670: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                            'port_c_scope_32681: {
                                'port_c_scope_32682: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN
                                        <= CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_32697: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_32787: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_32788: {
                                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_32699: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_32718: {
                                                        'port_c_scope_32719: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_32742: {
                                                                    free(
                                                                        *(*(*(*CGlobals::iHNL.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::iHNL.offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::iHNL.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::iHNL.offset(k as isize) as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::iHNL as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_32469: {
                    'port_c_scope_32470: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                            'port_c_scope_32481: {
                                'port_c_scope_32482: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN
                                        <= CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_32497: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_32587: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_32588: {
                                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_32499: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_32518: {
                                                        'port_c_scope_32519: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_32542: {
                                                                    free(
                                                                        *(*(*(*CGlobals::iCntHNL.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::iCntHNL
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::iCntHNL.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::iCntHNL.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::iCntHNL as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_32085: {
                    'port_c_scope_32086: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                            'port_c_scope_32293: {
                                'port_c_scope_32294: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_32309: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_32399: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_32400: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_32311: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_32330: {
                                                        'port_c_scope_32331: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_32354: {
                                                                    free(
                                                                        *(*(*(*CGlobals::HCH.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::HCH.offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::HCH.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::HCH.offset(k as isize) as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::HCH as *mut ::core::ffi::c_void);
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_32090: {
                            'port_c_scope_32091: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_32102: {
                                        'port_c_scope_32103: {
                                            Mc_AN = 0 as ::core::ffi::c_int;
                                            while Mc_AN
                                                <= CGlobals::Matomnum
                                                    + CGlobals::MatomnumF
                                                    + CGlobals::MatomnumS
                                            {
                                                'port_c_scope_32118: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_32208: {
                                                            Gc_AN = 0 as ::core::ffi::c_int;
                                                            tno0 = 1 as ::core::ffi::c_int;
                                                            *CGlobals::FNAN.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ) = 0 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_32209: {
                                                            Gc_AN = *CGlobals::S_M2G
                                                                .offset(Mc_AN as isize);
                                                            Cwan = *CGlobals::WhatSpecies
                                                                .offset(Gc_AN as isize);
                                                            tno0 = *CGlobals::Spe_Total_NO
                                                                .offset(Cwan as isize);
                                                        }
                                                    }
                                                    'port_c_scope_32120: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_32139: {
                                                                'port_c_scope_32140: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno0 {
                                                                        'port_c_scope_32163: {
                                                                            free(
                                                                                *(*(*(*CGlobals::iHCH.offset(k as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::iHCH
                                                                        .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::iHCH.offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        free(*CGlobals::iHCH.offset(k as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    k += 1;
                                }
                            }
                            free(CGlobals::iHCH as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
            if CGlobals::xmcd_calc == 1 as ::core::ffi::c_int {
                'port_c_scope_31851: {
                    free(CGlobals::pre_spin_moment as *mut ::core::ffi::c_void);
                    'port_c_scope_31853: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_31864: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_31866: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_31881: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_32013: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_32014: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_31883: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_31902: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_31960: {
                                                                tno1 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_31961: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_NO
                                                                    .offset(Hwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_31904: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_31927: {
                                                                    free(
                                                                        *(*(*(*CGlobals::H_XMCD.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::H_XMCD
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::H_XMCD.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::H_XMCD.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::H_XMCD as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_31651: {
                    'port_c_scope_31652: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_31663: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_31665: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_31680: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_31770: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_31771: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_31682: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_31701: {
                                                        'port_c_scope_31702: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_31725: {
                                                                    free(
                                                                        *(*(*(*CGlobals::H_Hub.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::H_Hub
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::H_Hub.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(
                                    *CGlobals::H_Hub.offset(k as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::H_Hub as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
            {
                'port_c_scope_31517: {
                    'port_c_scope_31518: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= CGlobals::Nmul {
                            'port_c_scope_31529: {
                                'port_c_scope_31530: {
                                    a = 0 as ::core::ffi::c_int;
                                    while a < 7 as ::core::ffi::c_int {
                                        'port_c_scope_31545: {
                                            'port_c_scope_31546: {
                                                b = 0 as ::core::ffi::c_int;
                                                while b < 7 as ::core::ffi::c_int {
                                                    'port_c_scope_31565: {
                                                        'port_c_scope_31566: {
                                                            c = 0 as ::core::ffi::c_int;
                                                            while c < 7 as ::core::ffi::c_int {
                                                                'port_c_scope_31589: {
                                                                    free(
                                                                        *(*(*(*CGlobals::Coulomb_Array.offset(i as isize)).offset(a as isize))
                                                                            .offset(b as isize))
                                                                            .offset(c as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                c += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::Coulomb_Array
                                                                .offset(i as isize))
                                                            .offset(a as isize))
                                                            .offset(b as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    b += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::Coulomb_Array.offset(i as isize))
                                                    .offset(a as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        a += 1;
                                    }
                                }
                                free(*CGlobals::Coulomb_Array.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::Coulomb_Array as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
                && (CGlobals::dc_Type == 2 as ::core::ffi::c_int
                    || CGlobals::dc_Type == 4 as ::core::ffi::c_int)
            {
                'port_c_scope_31369: {
                    'port_c_scope_31370: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= CGlobals::Nmul {
                            'port_c_scope_31381: {
                                'port_c_scope_31382: {
                                    a = 0 as ::core::ffi::c_int;
                                    while a < 4 as ::core::ffi::c_int {
                                        'port_c_scope_31397: {
                                            'port_c_scope_31398: {
                                                b = 0 as ::core::ffi::c_int;
                                                while b < 2 as ::core::ffi::c_int {
                                                    'port_c_scope_31418: {
                                                        'port_c_scope_31419: {
                                                            c = 0 as ::core::ffi::c_int;
                                                            while c < 7 as ::core::ffi::c_int {
                                                                'port_c_scope_31443: {
                                                                    free(
                                                                        *(*(*(*CGlobals::AMF_Array.offset(i as isize)).offset(a as isize))
                                                                            .offset(b as isize))
                                                                            .offset(c as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                c += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::AMF_Array
                                                                .offset(i as isize))
                                                            .offset(a as isize))
                                                            .offset(b as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    b += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::AMF_Array.offset(i as isize))
                                                    .offset(a as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        a += 1;
                                    }
                                }
                                free(*CGlobals::AMF_Array.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::AMF_Array as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_31263: {
                    'port_c_scope_31264: {
                        Mc_AN = 0 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_31275: {
                                if Mc_AN == 0 as ::core::ffi::c_int {
                                    'port_c_scope_31317: {
                                        Gc_AN = 0 as ::core::ffi::c_int;
                                        tno0 = 1 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_31318: {
                                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                    }
                                }
                                'port_c_scope_31277: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < tno0 {
                                        'port_c_scope_31292: {
                                            free(
                                                *(*CGlobals::H_Zeeman_NCO.offset(Mc_AN as isize))
                                                    .offset(i as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                                free(*CGlobals::H_Zeeman_NCO.offset(Mc_AN as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            Mc_AN += 1;
                        }
                    }
                    free(CGlobals::H_Zeeman_NCO as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_31075: {
                    'port_c_scope_31076: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] {
                            'port_c_scope_31087: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_31089: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_31104: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_31194: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_31195: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_31106: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_31125: {
                                                        'port_c_scope_31126: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_31149: {
                                                                    free(
                                                                        *(*(*(*CGlobals::iHNL0.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::iHNL0
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::iHNL0.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(
                                    *CGlobals::iHNL0.offset(k as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::iHNL0 as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_21680: {
                k = 0 as ::core::ffi::c_int;
                while k < 3 as ::core::ffi::c_int {
                    'port_c_scope_30906: {
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        'port_c_scope_30908: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_30923: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_31013: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_31014: {
                                            Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_30925: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_30944: {
                                                'port_c_scope_30945: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_30968: {
                                                            free(
                                                                *(*(*(*CGlobals::OLP_L
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::OLP_L.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::OLP_L.offset(k as isize))
                                            .offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::OLP_L.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::OLP_L as *mut ::core::ffi::c_void);
            'port_c_scope_21682: {
                k = 0 as ::core::ffi::c_int;
                while k < 4 as ::core::ffi::c_int {
                    'port_c_scope_30575: {
                        'port_c_scope_30576: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN
                                < CGlobals::Matomnum
                                    + CGlobals::MatomnumF
                                    + CGlobals::MatomnumS
                                    + 2 as ::core::ffi::c_int
                            {
                                'port_c_scope_30591: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_30677: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                            fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                        }
                                    } else if Mc_AN == CGlobals::Matomnum + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_30680: {
                                            tno0 = CGlobals::List_YOUSO
                                                [7 as ::core::ffi::c_int as usize];
                                            fan = CGlobals::List_YOUSO
                                                [8 as ::core::ffi::c_int as usize];
                                        }
                                    } else if (CGlobals::Hub_U_switch == 0 as ::core::ffi::c_int
                                        || CGlobals::Hub_U_occupation != 1 as ::core::ffi::c_int
                                        || CGlobals::core_hole_state_flag
                                            != 1 as ::core::ffi::c_int)
                                        && (0 as ::core::ffi::c_int) < k
                                        && (CGlobals::Matomnum + 1 as ::core::ffi::c_int) < Mc_AN
                                        && Mc_AN
                                            <= CGlobals::Matomnum
                                                + CGlobals::MatomnumF
                                                + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_30683: {
                                            Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = 1 as ::core::ffi::c_int;
                                            fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                        }
                                    } else if Mc_AN
                                        <= CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_30686: {
                                            Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                            fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                        }
                                    } else {
                                        'port_c_scope_30687: {
                                            tno0 = CGlobals::List_YOUSO
                                                [7 as ::core::ffi::c_int as usize];
                                            fan = CGlobals::List_YOUSO
                                                [8 as ::core::ffi::c_int as usize];
                                        }
                                    }
                                    'port_c_scope_30593: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= fan {
                                            'port_c_scope_30612: {
                                                'port_c_scope_30613: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_30636: {
                                                            free(
                                                                *(*(*(*CGlobals::OLP
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::OLP.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::OLP.offset(k as isize)).offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::OLP.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::OLP as *mut ::core::ffi::c_void);
            if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_30304: {
                    'port_c_scope_30305: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 4 as ::core::ffi::c_int {
                            'port_c_scope_30316: {
                                'port_c_scope_30317: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN
                                        < CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                            + 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_30332: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_30418: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                    fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                                }
                                            } else if Mc_AN
                                                == CGlobals::Matomnum + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_30421: {
                                                    tno0 = CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize];
                                                    fan = CGlobals::List_YOUSO
                                                        [8 as ::core::ffi::c_int as usize];
                                                }
                                            } else if Mc_AN
                                                <= CGlobals::Matomnum
                                                    + CGlobals::MatomnumF
                                                    + CGlobals::MatomnumS
                                            {
                                                'port_c_scope_30424: {
                                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                    fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                                }
                                            } else {
                                                'port_c_scope_30425: {
                                                    tno0 = CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize];
                                                    fan = CGlobals::List_YOUSO
                                                        [8 as ::core::ffi::c_int as usize];
                                                }
                                            }
                                            'port_c_scope_30334: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= fan {
                                                    'port_c_scope_30353: {
                                                        'port_c_scope_30354: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_30377: {
                                                                    free(
                                                                        *(*(*(*CGlobals::OLP_CH.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::OLP_CH
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::OLP_CH.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::OLP_CH.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::OLP_CH as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_30113: {
                    'port_c_scope_30114: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 4 as ::core::ffi::c_int {
                            'port_c_scope_30125: {
                                'port_c_scope_30126: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN
                                        <= CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_30141: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_30231: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_30232: {
                                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_30143: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_30162: {
                                                        'port_c_scope_30163: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_30186: {
                                                                    free(
                                                                        *(*(*(*CGlobals::CntOLP.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::CntOLP
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::CntOLP.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::CntOLP.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::CntOLP as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_21686: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_29943: {
                        'port_c_scope_29944: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN
                                <= CGlobals::Matomnum + CGlobals::MatomnumF + CGlobals::MatomnumS
                            {
                                'port_c_scope_29959: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_30049: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_30050: {
                                            Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_29961: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_29980: {
                                                'port_c_scope_29981: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_30004: {
                                                            free(
                                                                *(*(*(*CGlobals::H
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::H.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(*(*CGlobals::H.offset(k as isize)).offset(Mc_AN as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::H.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::H as *mut ::core::ffi::c_void);
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_29750: {
                    'port_c_scope_29751: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_29762: {
                                'port_c_scope_29763: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN
                                        <= CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_29778: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_29868: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_29869: {
                                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_CNO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_29780: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_29799: {
                                                        'port_c_scope_29800: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_29823: {
                                                                    free(
                                                                        *(*(*(*CGlobals::CntH.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::CntH.offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::CntH.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::CntH.offset(k as isize) as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::CntH as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_21689: {
                so = 0 as ::core::ffi::c_int;
                while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_29492: {
                        'port_c_scope_29493: {
                            k = 0 as ::core::ffi::c_int;
                            while k < 4 as ::core::ffi::c_int {
                                'port_c_scope_29508: {
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    'port_c_scope_29510: {
                                        Mc_AN = 0 as ::core::ffi::c_int;
                                        while Mc_AN < CGlobals::Matomnum + 2 as ::core::ffi::c_int {
                                            'port_c_scope_29529: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_29630: {
                                                        Gc_AN = 0 as ::core::ffi::c_int;
                                                        tno0 = 1 as ::core::ffi::c_int;
                                                        fan =
                                                            *CGlobals::FNAN.offset(Gc_AN as isize);
                                                    }
                                                } else if CGlobals::Matomnum
                                                    + 1 as ::core::ffi::c_int
                                                    <= Mc_AN
                                                {
                                                    'port_c_scope_29633: {
                                                        fan = CGlobals::List_YOUSO
                                                            [8 as ::core::ffi::c_int as usize];
                                                        tno0 = CGlobals::List_YOUSO
                                                            [7 as ::core::ffi::c_int as usize];
                                                    }
                                                } else {
                                                    'port_c_scope_29634: {
                                                        Gc_AN =
                                                            *CGlobals::F_M2G.offset(Mc_AN as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno0 = *CGlobals::Spe_Total_NO
                                                            .offset(Cwan as isize);
                                                        fan =
                                                            *CGlobals::FNAN.offset(Gc_AN as isize);
                                                    }
                                                }
                                                'port_c_scope_29531: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN < fan + 1 as ::core::ffi::c_int {
                                                        'port_c_scope_29554: {
                                                            'port_c_scope_29555: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_29582: {
                                                                        free(
                                                                            *(*(*(*(*CGlobals::DS_NL.offset(so as isize)).offset(k as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                        );
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            free(
                                                                *(*(*(*CGlobals::DS_NL
                                                                    .offset(so as isize))
                                                                .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::DS_NL.offset(so as isize))
                                                        .offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            Mc_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::DS_NL.offset(so as isize)).offset(k as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                k += 1;
                            }
                        }
                        free(*CGlobals::DS_NL.offset(so as isize) as *mut ::core::ffi::c_void);
                    }
                    so += 1;
                }
            }
            free(CGlobals::DS_NL as *mut ::core::ffi::c_void);
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_29211: {
                    'port_c_scope_29212: {
                        so = 0 as ::core::ffi::c_int;
                        while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
                            'port_c_scope_29223: {
                                'port_c_scope_29224: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 4 as ::core::ffi::c_int {
                                        'port_c_scope_29239: {
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                            'port_c_scope_29241: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN
                                                    < CGlobals::Matomnum + 2 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_29260: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_29361: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                                fan = *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize);
                                                            }
                                                        } else if CGlobals::Matomnum
                                                            + 1 as ::core::ffi::c_int
                                                            <= Mc_AN
                                                        {
                                                            'port_c_scope_29364: {
                                                                fan = CGlobals::List_YOUSO[8
                                                                    as ::core::ffi::c_int
                                                                    as usize];
                                                                tno0 = CGlobals::List_YOUSO[7
                                                                    as ::core::ffi::c_int
                                                                    as usize];
                                                            }
                                                        } else {
                                                            'port_c_scope_29365: {
                                                                Gc_AN = *CGlobals::F_M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_CNO
                                                                    .offset(Cwan as isize);
                                                                fan = *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize);
                                                            }
                                                        }
                                                        'port_c_scope_29262: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                < fan + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_29285: {
                                                                    'port_c_scope_29286: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_29313: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::CntDS_NL.offset(so as isize)).offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::CntDS_NL.offset(so as isize)).offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::CntDS_NL
                                                                .offset(so as isize))
                                                            .offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::CntDS_NL.offset(so as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*CGlobals::CntDS_NL.offset(so as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            so += 1;
                        }
                    }
                    free(CGlobals::CntDS_NL as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::LNO_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_28847: {
                    'port_c_scope_28848: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_29152: {
                                'port_c_scope_29153: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN
                                        <= CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_29168: {
                                            free(
                                                *(*CGlobals::LNO_coes.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::LNO_coes.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::LNO_coes as *mut ::core::ffi::c_void);
                    'port_c_scope_28850: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_29087: {
                                'port_c_scope_29088: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN
                                        <= CGlobals::Matomnum
                                            + CGlobals::MatomnumF
                                            + CGlobals::MatomnumS
                                    {
                                        'port_c_scope_29103: {
                                            free(
                                                *(*CGlobals::LNO_pops.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::LNO_pops.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::LNO_pops as *mut ::core::ffi::c_void);
                    'port_c_scope_28852: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_28863: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_28865: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                        'port_c_scope_28880: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_29012: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_29013: {
                                                    Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_28882: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_28901: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_28959: {
                                                                tno1 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_28960: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_NO
                                                                    .offset(Hwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_28903: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_28926: {
                                                                    free(
                                                                        *(*(*(*CGlobals::DM0.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::DM0.offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::DM0.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::DM0.offset(k as isize) as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::DM0 as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Mixing_switch == 5 as ::core::ffi::c_int {
                'port_c_scope_27770: {
                    'port_c_scope_27771: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                            'port_c_scope_28589: {
                                'port_c_scope_28590: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_28605: {
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                            'port_c_scope_28607: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN <= CGlobals::Matomnum {
                                                    'port_c_scope_28626: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_28770: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_28771: {
                                                                Gc_AN = *CGlobals::S_M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_28628: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_28651: {
                                                                    if Mc_AN
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_28717: {
                                                                            tno1 = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_28718: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno1 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                        }
                                                                    }
                                                                    'port_c_scope_28653: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_28680: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::HisH1.offset(m as isize)).offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::HisH1.offset(m as isize)).offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::HisH1
                                                                .offset(m as isize))
                                                            .offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::HisH1.offset(m as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(
                                    *CGlobals::HisH1.offset(m as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::HisH1 as *mut ::core::ffi::c_void);
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_28311: {
                            'port_c_scope_28312: {
                                m = 0 as ::core::ffi::c_int;
                                while m < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_28323: {
                                        'port_c_scope_28324: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < CGlobals::SpinP_switch {
                                                'port_c_scope_28339: {
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                    'port_c_scope_28341: {
                                                        Mc_AN = 0 as ::core::ffi::c_int;
                                                        while Mc_AN <= CGlobals::Matomnum {
                                                            'port_c_scope_28360: {
                                                                if Mc_AN == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_28504: {
                                                                        Gc_AN =
                                                                            0 as ::core::ffi::c_int;
                                                                        tno0 =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_28505: {
                                                                        Gc_AN = *CGlobals::S_M2G
                                                                            .offset(Mc_AN as isize);
                                                                        Cwan =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                );
                                                                        tno0 =
                                                                            *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Cwan as isize,
                                                                                );
                                                                    }
                                                                }
                                                                'port_c_scope_28362: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_28385: {
                                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_28451: {
                                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                                }
                                                                            } else {
                                                                                'port_c_scope_28452: {
                                                                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                                                        .offset(h_AN as isize);
                                                                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                                                                }
                                                                            }
                                                                            'port_c_scope_28387: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno0 {
                                                                                    'port_c_scope_28414: {
                                                                                        free(
                                                                                            *(*(*(*(*CGlobals::HisH2.offset(m as isize)).offset(k as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                        );
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            free(
                                                                                *(*(*(*CGlobals::HisH2.offset(m as isize)).offset(k as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::HisH2
                                                                        .offset(m as isize))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            Mc_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::HisH2.offset(m as isize))
                                                            .offset(k as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                k += 1;
                                            }
                                        }
                                        free(*CGlobals::HisH2.offset(m as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    m += 1;
                                }
                            }
                            free(CGlobals::HisH2 as *mut ::core::ffi::c_void);
                        }
                    }
                    'port_c_scope_27774: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                            'port_c_scope_28056: {
                                'port_c_scope_28057: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_28072: {
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                            'port_c_scope_28074: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN <= CGlobals::Matomnum {
                                                    'port_c_scope_28093: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_28237: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_28238: {
                                                                Gc_AN = *CGlobals::S_M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_28095: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_28118: {
                                                                    if Mc_AN
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_28184: {
                                                                            tno1 = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_28185: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno1 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                        }
                                                                    }
                                                                    'port_c_scope_28120: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_28147: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::ResidualH1.offset(m as isize)).offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::ResidualH1.offset(m as isize)).offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::ResidualH1
                                                                .offset(m as isize))
                                                            .offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::ResidualH1.offset(m as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*CGlobals::ResidualH1.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ResidualH1 as *mut ::core::ffi::c_void);
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_27778: {
                            'port_c_scope_27779: {
                                m = 0 as ::core::ffi::c_int;
                                while m < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_27790: {
                                        'port_c_scope_27791: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < CGlobals::SpinP_switch {
                                                'port_c_scope_27806: {
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                    'port_c_scope_27808: {
                                                        Mc_AN = 0 as ::core::ffi::c_int;
                                                        while Mc_AN <= CGlobals::Matomnum {
                                                            'port_c_scope_27827: {
                                                                if Mc_AN == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_27971: {
                                                                        Gc_AN =
                                                                            0 as ::core::ffi::c_int;
                                                                        tno0 =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_27972: {
                                                                        Gc_AN = *CGlobals::S_M2G
                                                                            .offset(Mc_AN as isize);
                                                                        Cwan =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                );
                                                                        tno0 =
                                                                            *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Cwan as isize,
                                                                                );
                                                                    }
                                                                }
                                                                'port_c_scope_27829: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_27852: {
                                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_27918: {
                                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                                }
                                                                            } else {
                                                                                'port_c_scope_27919: {
                                                                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                                                        .offset(h_AN as isize);
                                                                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                                                                }
                                                                            }
                                                                            'port_c_scope_27854: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno0 {
                                                                                    'port_c_scope_27881: {
                                                                                        free(
                                                                                            *(*(*(*(*CGlobals::ResidualH2.offset(m as isize)).offset(k as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                        );
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            free(
                                                                                *(*(*(*CGlobals::ResidualH2.offset(m as isize)).offset(k as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::ResidualH2
                                                                        .offset(m as isize))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            Mc_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::ResidualH2.offset(m as isize))
                                                            .offset(k as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                k += 1;
                                            }
                                        }
                                        free(*CGlobals::ResidualH2.offset(m as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    m += 1;
                                }
                            }
                            free(CGlobals::ResidualH2 as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
            if CGlobals::Mixing_switch == 1 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 6 as ::core::ffi::c_int
            {
                'port_c_scope_27224: {
                    'port_c_scope_27225: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                            'port_c_scope_27507: {
                                'port_c_scope_27508: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_27523: {
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                            'port_c_scope_27525: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN <= CGlobals::Matomnum {
                                                    'port_c_scope_27544: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_27688: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_27689: {
                                                                Gc_AN = *CGlobals::S_M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_27546: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_27569: {
                                                                    if Mc_AN
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_27635: {
                                                                            tno1 = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_27636: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno1 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                        }
                                                                    }
                                                                    'port_c_scope_27571: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_27598: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::HisH1.offset(m as isize)).offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::HisH1.offset(m as isize)).offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::HisH1
                                                                .offset(m as isize))
                                                            .offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::HisH1.offset(m as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(
                                    *CGlobals::HisH1.offset(m as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::HisH1 as *mut ::core::ffi::c_void);
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_27229: {
                            'port_c_scope_27230: {
                                m = 0 as ::core::ffi::c_int;
                                while m < CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_27241: {
                                        'port_c_scope_27242: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < CGlobals::SpinP_switch {
                                                'port_c_scope_27257: {
                                                    *CGlobals::FNAN
                                                        .offset(0 as ::core::ffi::c_int as isize) =
                                                        0 as ::core::ffi::c_int;
                                                    'port_c_scope_27259: {
                                                        Mc_AN = 0 as ::core::ffi::c_int;
                                                        while Mc_AN <= CGlobals::Matomnum {
                                                            'port_c_scope_27278: {
                                                                if Mc_AN == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_27422: {
                                                                        Gc_AN =
                                                                            0 as ::core::ffi::c_int;
                                                                        tno0 =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_27423: {
                                                                        Gc_AN = *CGlobals::S_M2G
                                                                            .offset(Mc_AN as isize);
                                                                        Cwan =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                );
                                                                        tno0 =
                                                                            *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Cwan as isize,
                                                                                );
                                                                    }
                                                                }
                                                                'port_c_scope_27280: {
                                                                    h_AN = 0 as ::core::ffi::c_int;
                                                                    while h_AN
                                                                        <= *CGlobals::FNAN
                                                                            .offset(Gc_AN as isize)
                                                                    {
                                                                        'port_c_scope_27303: {
                                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_27369: {
                                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                                }
                                                                            } else {
                                                                                'port_c_scope_27370: {
                                                                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                                                        .offset(h_AN as isize);
                                                                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                                                                }
                                                                            }
                                                                            'port_c_scope_27305: {
                                                                                i = 0 as ::core::ffi::c_int;
                                                                                while i < tno0 {
                                                                                    'port_c_scope_27332: {
                                                                                        free(
                                                                                            *(*(*(*(*CGlobals::HisH2.offset(m as isize)).offset(k as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                        );
                                                                                    }
                                                                                    i += 1;
                                                                                }
                                                                            }
                                                                            free(
                                                                                *(*(*(*CGlobals::HisH2.offset(m as isize)).offset(k as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        h_AN += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::HisH2
                                                                        .offset(m as isize))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            Mc_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::HisH2.offset(m as isize))
                                                            .offset(k as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                k += 1;
                                            }
                                        }
                                        free(*CGlobals::HisH2.offset(m as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    m += 1;
                                }
                            }
                            free(CGlobals::HisH2 as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
            'port_c_scope_21695: {
                m = 0 as ::core::ffi::c_int;
                while m < CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] {
                    'port_c_scope_27011: {
                        'port_c_scope_27012: {
                            k = 0 as ::core::ffi::c_int;
                            while k <= CGlobals::SpinP_switch {
                                'port_c_scope_27027: {
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    'port_c_scope_27029: {
                                        Mc_AN = 0 as ::core::ffi::c_int;
                                        while Mc_AN <= CGlobals::Matomnum {
                                            'port_c_scope_27048: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_27150: {
                                                        Gc_AN = 0 as ::core::ffi::c_int;
                                                        tno0 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_27151: {
                                                        Gc_AN =
                                                            *CGlobals::M2G.offset(Mc_AN as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno0 = *CGlobals::Spe_Total_NO
                                                            .offset(Cwan as isize);
                                                    }
                                                }
                                                'port_c_scope_27050: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_27073: {
                                                            'port_c_scope_27074: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_27101: {
                                                                        free(
                                                                            *(*(*(*(*CGlobals::DM.offset(m as isize)).offset(k as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                        );
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            free(
                                                                *(*(*(*CGlobals::DM
                                                                    .offset(m as isize))
                                                                .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::DM.offset(m as isize))
                                                        .offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            Mc_AN += 1;
                                        }
                                    }
                                    free(*(*CGlobals::DM.offset(m as isize)).offset(k as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                k += 1;
                            }
                        }
                        free(*CGlobals::DM.offset(m as isize) as *mut ::core::ffi::c_void);
                    }
                    m += 1;
                }
            }
            free(CGlobals::DM as *mut ::core::ffi::c_void);
            if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
                && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
            {
                'port_c_scope_26544: {
                    'port_c_scope_26545: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_26783: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_26785: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_26800: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_26932: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_26933: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_26802: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_26821: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_26879: {
                                                                tno1 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_26880: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno1 = *CGlobals::Spe_Total_NO
                                                                    .offset(Hwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_26823: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_26846: {
                                                                    free(
                                                                        *(*(*(*CGlobals::ParDM.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::ParDM
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::ParDM.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(
                                    *CGlobals::ParDM.offset(k as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::ParDM as *mut ::core::ffi::c_void);
                    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                        'port_c_scope_26549: {
                            'port_c_scope_26550: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 2 as ::core::ffi::c_int {
                                    'port_c_scope_26561: {
                                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                            0 as ::core::ffi::c_int;
                                        'port_c_scope_26563: {
                                            Mc_AN = 0 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_26578: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_26710: {
                                                            Gc_AN = 0 as ::core::ffi::c_int;
                                                            tno0 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_26711: {
                                                            Gc_AN = *CGlobals::M2G
                                                                .offset(Mc_AN as isize);
                                                            Cwan = *CGlobals::WhatSpecies
                                                                .offset(Gc_AN as isize);
                                                            tno0 = *CGlobals::Spe_Total_NO
                                                                .offset(Cwan as isize);
                                                        }
                                                    }
                                                    'port_c_scope_26580: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_26599: {
                                                                if Mc_AN == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_26657: {
                                                                        tno1 =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_26658: {
                                                                        Gh_AN = *(*CGlobals::natn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize);
                                                                        Hwan =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                        tno1 =
                                                                            *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                    }
                                                                }
                                                                'port_c_scope_26601: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno0 {
                                                                        'port_c_scope_26624: {
                                                                            free(
                                                                                *(*(*(*CGlobals::iParDM.offset(k as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::iParDM
                                                                        .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::iParDM.offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        free(*CGlobals::iParDM.offset(k as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    k += 1;
                                }
                            }
                            free(CGlobals::iParDM as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
            if CGlobals::cal_partial_charge == 1 as ::core::ffi::c_int {
                'port_c_scope_26360: {
                    'port_c_scope_26361: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= 1 as ::core::ffi::c_int {
                            'port_c_scope_26372: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_26374: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_26389: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_26479: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_26480: {
                                                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_26391: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_26410: {
                                                        'port_c_scope_26411: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_26434: {
                                                                    free(
                                                                        *(*(*(*CGlobals::Partial_DM.offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::Partial_DM
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::Partial_DM.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::Partial_DM.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::Partial_DM as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_26172: {
                    'port_c_scope_26173: {
                        m = 0 as ::core::ffi::c_int;
                        while m < 2 as ::core::ffi::c_int {
                            'port_c_scope_26184: {
                                'port_c_scope_26185: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_26200: {
                                            'port_c_scope_26201: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN <= CGlobals::Matomnum {
                                                    'port_c_scope_26220: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_26278: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_26279: {
                                                                Gc_AN = *CGlobals::M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_26222: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_26245: {
                                                                    free(
                                                                        *(*(*(*CGlobals::DM_onsite.offset(m as isize)).offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::DM_onsite
                                                                .offset(m as isize))
                                                            .offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::DM_onsite.offset(m as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*CGlobals::DM_onsite.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::DM_onsite as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_26008: {
                    'port_c_scope_26009: {
                        k = 0 as ::core::ffi::c_int;
                        while k <= CGlobals::SpinP_switch {
                            'port_c_scope_26020: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_26022: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF {
                                        'port_c_scope_26037: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_26087: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_26088: {
                                                    Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_26039: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno0 {
                                                    'port_c_scope_26058: {
                                                        free(
                                                            *(*(*CGlobals::v_eff
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(i as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::v_eff.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(
                                    *CGlobals::v_eff.offset(k as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::v_eff as *mut ::core::ffi::c_void);
                }
            }
            if (CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int)
                && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
            {
                'port_c_scope_25776: {
                    'port_c_scope_25777: {
                        m = 0 as ::core::ffi::c_int;
                        while m < 2 as ::core::ffi::c_int {
                            'port_c_scope_25788: {
                                'port_c_scope_25789: {
                                    s1 = 0 as ::core::ffi::c_int;
                                    while s1 < 2 as ::core::ffi::c_int {
                                        'port_c_scope_25804: {
                                            'port_c_scope_25805: {
                                                s2 = 0 as ::core::ffi::c_int;
                                                while s2 < 2 as ::core::ffi::c_int {
                                                    'port_c_scope_25824: {
                                                        'port_c_scope_25825: {
                                                            Mc_AN = 0 as ::core::ffi::c_int;
                                                            while Mc_AN <= CGlobals::Matomnum {
                                                                'port_c_scope_25848: {
                                                                    if Mc_AN
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_25914: {
                                                                            Gc_AN = 0 as ::core::ffi::c_int;
                                                                            tno0 = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_25915: {
                                                                            Gc_AN = *CGlobals::M2G
                                                                                .offset(
                                                                                    Mc_AN as isize,
                                                                                );
                                                                            Cwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gc_AN as isize,
                                                                                );
                                                                            tno0 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Cwan as isize,
                                                                                );
                                                                        }
                                                                    }
                                                                    'port_c_scope_25850: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_25877: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::NC_OcpN.offset(m as isize)).offset(s1 as isize))
                                                                                        .offset(s2 as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::NC_OcpN.offset(m as isize)).offset(s1 as isize))
                                                                            .offset(s2 as isize))
                                                                            .offset(Mc_AN as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                Mc_AN += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::NC_OcpN
                                                                .offset(m as isize))
                                                            .offset(s1 as isize))
                                                            .offset(s2 as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    s2 += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::NC_OcpN.offset(m as isize))
                                                    .offset(s1 as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        s1 += 1;
                                    }
                                }
                                free(*CGlobals::NC_OcpN.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::NC_OcpN as *mut ::core::ffi::c_void);
                }
            }
            if (CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int)
                && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
            {
                'port_c_scope_25577: {
                    'port_c_scope_25578: {
                        s1 = 0 as ::core::ffi::c_int;
                        while s1 < 2 as ::core::ffi::c_int {
                            'port_c_scope_25589: {
                                'port_c_scope_25590: {
                                    s2 = 0 as ::core::ffi::c_int;
                                    while s2 < 2 as ::core::ffi::c_int {
                                        'port_c_scope_25606: {
                                            'port_c_scope_25607: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN
                                                    <= CGlobals::Matomnum + CGlobals::MatomnumF
                                                {
                                                    'port_c_scope_25627: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_25685: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_25686: {
                                                                Gc_AN = *CGlobals::F_M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_25629: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_25652: {
                                                                    free(
                                                                        *(*(*(*CGlobals::NC_v_eff.offset(s1 as isize)).offset(s2 as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::NC_v_eff
                                                                .offset(s1 as isize))
                                                            .offset(s2 as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::NC_v_eff.offset(s1 as isize))
                                                    .offset(s2 as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        s2 += 1;
                                    }
                                }
                                free(*CGlobals::NC_v_eff.offset(s1 as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            s1 += 1;
                        }
                    }
                    free(CGlobals::NC_v_eff as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Mixing_switch == 0 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 1 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 2 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 6 as ::core::ffi::c_int
            {
                'port_c_scope_25292: {
                    'port_c_scope_25293: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] {
                            'port_c_scope_25304: {
                                'port_c_scope_25305: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k <= CGlobals::SpinP_switch {
                                        'port_c_scope_25320: {
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                            'port_c_scope_25322: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN <= CGlobals::Matomnum {
                                                    'port_c_scope_25341: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_25485: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_25486: {
                                                                Gc_AN = *CGlobals::M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_25343: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_25366: {
                                                                    if Mc_AN
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_25432: {
                                                                            tno1 = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_25433: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno1 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                        }
                                                                    }
                                                                    'port_c_scope_25368: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_25395: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::ResidualDM.offset(m as isize)).offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::ResidualDM.offset(m as isize)).offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::ResidualDM
                                                                .offset(m as isize))
                                                            .offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::ResidualDM.offset(m as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*CGlobals::ResidualDM.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::ResidualDM as *mut ::core::ffi::c_void);
                }
            }
            if (CGlobals::Mixing_switch == 0 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 1 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 2 as ::core::ffi::c_int
                || CGlobals::Mixing_switch == 6 as ::core::ffi::c_int)
                && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
                && (CGlobals::SO_switch == 1 as ::core::ffi::c_int
                    || CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                    || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                    || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                    || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int)
            {
                'port_c_scope_24867: {
                    'port_c_scope_24977: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] {
                            'port_c_scope_24988: {
                                'port_c_scope_24989: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < 2 as ::core::ffi::c_int {
                                        'port_c_scope_25004: {
                                            *CGlobals::FNAN
                                                .offset(0 as ::core::ffi::c_int as isize) =
                                                0 as ::core::ffi::c_int;
                                            'port_c_scope_25006: {
                                                Mc_AN = 0 as ::core::ffi::c_int;
                                                while Mc_AN <= CGlobals::Matomnum {
                                                    'port_c_scope_25025: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_25169: {
                                                                Gc_AN = 0 as ::core::ffi::c_int;
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_25170: {
                                                                Gc_AN = *CGlobals::M2G
                                                                    .offset(Mc_AN as isize);
                                                                Cwan = *CGlobals::WhatSpecies
                                                                    .offset(Gc_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Cwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_25027: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_25050: {
                                                                    if Mc_AN
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_25116: {
                                                                            tno1 = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_25117: {
                                                                            Gh_AN =
                                                                                *(*CGlobals::natn
                                                                                    .offset(
                                                                                    Gc_AN as isize,
                                                                                ))
                                                                                .offset(
                                                                                    h_AN as isize,
                                                                                );
                                                                            Hwan = *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                            tno1 = *CGlobals::Spe_Total_NO
                                                                                .offset(
                                                                                    Hwan as isize,
                                                                                );
                                                                        }
                                                                    }
                                                                    'port_c_scope_25052: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno0 {
                                                                            'port_c_scope_25079: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::iResidualDM.offset(m as isize)).offset(k as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(h_AN as isize))
                                                                                        .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::iResidualDM.offset(m as isize)).offset(k as isize))
                                                                            .offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::iResidualDM
                                                                .offset(m as isize))
                                                            .offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    Mc_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::iResidualDM.offset(m as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*CGlobals::iResidualDM.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::iResidualDM as *mut ::core::ffi::c_void);
                }
            } else {
                'port_c_scope_24868: {
                    'port_c_scope_24869: {
                        m = 0 as ::core::ffi::c_int;
                        while m < CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] {
                            'port_c_scope_24880: {
                                free(
                                    *(*(*(*(*CGlobals::iResidualDM.offset(m as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                );
                                free(
                                    *(*(*(*CGlobals::iResidualDM.offset(m as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                );
                                free(
                                    *(*(*CGlobals::iResidualDM.offset(m as isize))
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                );
                                free(
                                    *(*CGlobals::iResidualDM.offset(m as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_void,
                                );
                                free(*CGlobals::iResidualDM.offset(m as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            m += 1;
                        }
                    }
                    free(CGlobals::iResidualDM as *mut ::core::ffi::c_void);
                }
            }
            'port_c_scope_21705: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_24662: {
                        'port_c_scope_24663: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_24678: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_24810: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_24811: {
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_24680: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_24699: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_24757: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_24758: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_24701: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_24724: {
                                                            free(
                                                                *(*(*(*CGlobals::EDM
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::EDM.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::EDM.offset(k as isize)).offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::EDM.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::EDM as *mut ::core::ffi::c_void);
            'port_c_scope_21707: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_24449: {
                        'port_c_scope_24450: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN <= CGlobals::Matomnum {
                                'port_c_scope_24465: {
                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                        'port_c_scope_24597: {
                                            Gc_AN = 0 as ::core::ffi::c_int;
                                            tno0 = 1 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_24598: {
                                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                        }
                                    }
                                    'port_c_scope_24467: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_24486: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_24544: {
                                                        tno1 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_24545: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_NO
                                                            .offset(Hwan as isize);
                                                    }
                                                }
                                                'port_c_scope_24488: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno0 {
                                                        'port_c_scope_24511: {
                                                            free(
                                                                *(*(*(*CGlobals::PDM
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::PDM.offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::PDM.offset(k as isize)).offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::PDM.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::PDM as *mut ::core::ffi::c_void);
            'port_c_scope_21709: {
                m = 0 as ::core::ffi::c_int;
                while m < CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] {
                    'port_c_scope_24187: {
                        'port_c_scope_24188: {
                            k = 0 as ::core::ffi::c_int;
                            while k < 2 as ::core::ffi::c_int {
                                'port_c_scope_24203: {
                                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                        0 as ::core::ffi::c_int;
                                    'port_c_scope_24205: {
                                        Mc_AN = 0 as ::core::ffi::c_int;
                                        while Mc_AN <= CGlobals::Matomnum {
                                            'port_c_scope_24224: {
                                                if Mc_AN == 0 as ::core::ffi::c_int {
                                                    'port_c_scope_24368: {
                                                        Gc_AN = 0 as ::core::ffi::c_int;
                                                        tno0 = 1 as ::core::ffi::c_int;
                                                    }
                                                } else {
                                                    'port_c_scope_24369: {
                                                        Gc_AN =
                                                            *CGlobals::M2G.offset(Mc_AN as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno0 = *CGlobals::Spe_Total_NO
                                                            .offset(Cwan as isize);
                                                    }
                                                }
                                                'port_c_scope_24226: {
                                                    h_AN = 0 as ::core::ffi::c_int;
                                                    while h_AN
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_24249: {
                                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                                'port_c_scope_24315: {
                                                                    tno1 = 1 as ::core::ffi::c_int;
                                                                }
                                                            } else {
                                                                'port_c_scope_24316: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno1 = *CGlobals::Spe_Total_NO
                                                                        .offset(Hwan as isize);
                                                                }
                                                            }
                                                            'port_c_scope_24251: {
                                                                i = 0 as ::core::ffi::c_int;
                                                                while i < tno0 {
                                                                    'port_c_scope_24278: {
                                                                        free(
                                                                            *(*(*(*(*CGlobals::iDM.offset(m as isize)).offset(k as isize))
                                                                                .offset(Mc_AN as isize))
                                                                                .offset(h_AN as isize))
                                                                                .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                        );
                                                                    }
                                                                    i += 1;
                                                                }
                                                            }
                                                            free(
                                                                *(*(*(*CGlobals::iDM
                                                                    .offset(m as isize))
                                                                .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        h_AN += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::iDM.offset(m as isize))
                                                        .offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            Mc_AN += 1;
                                        }
                                    }
                                    free(*(*CGlobals::iDM.offset(m as isize)).offset(k as isize)
                                        as *mut ::core::ffi::c_void);
                                }
                                k += 1;
                            }
                        }
                        free(*CGlobals::iDM.offset(m as isize) as *mut ::core::ffi::c_void);
                    }
                    m += 1;
                }
            }
            free(CGlobals::iDM as *mut ::core::ffi::c_void);
            if CGlobals::Solver == 1 as ::core::ffi::c_int
                || CGlobals::Solver == 5 as ::core::ffi::c_int
            {
                'port_c_scope_23977: {
                    let mut Msize: *mut ::core::ffi::c_int =
                        ::core::ptr::null_mut::<::core::ffi::c_int>();
                    let mut myid1: ::core::ffi::c_int = 0;
                    Msize = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::Matomnum + 2 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                    if CGlobals::Solver == 1 as ::core::ffi::c_int
                        || CGlobals::Solver == 5 as ::core::ffi::c_int
                    {
                        'port_c_scope_23990: {
                            'port_c_scope_23991: {
                                Mc_AN = 0 as ::core::ffi::c_int;
                                while Mc_AN <= CGlobals::Matomnum {
                                    'port_c_scope_24002: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            n2 = 1 as ::core::ffi::c_int;
                                        } else {
                                            'port_c_scope_24055: {
                                                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                                num = 1 as ::core::ffi::c_int;
                                                'port_c_scope_24058: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i
                                                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                                                    {
                                                        'port_c_scope_24069: {
                                                            Gi = *(*CGlobals::natn
                                                                .offset(Gc_AN as isize))
                                                            .offset(i as isize);
                                                            wanA = *CGlobals::WhatSpecies
                                                                .offset(Gi as isize);
                                                            num += *CGlobals::Spe_Total_CNO
                                                                .offset(wanA as isize);
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                n2 = num + 2 as ::core::ffi::c_int;
                                            }
                                        }
                                        *Msize.offset(Mc_AN as isize) = n2;
                                        'port_c_scope_24005: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < n2 {
                                                'port_c_scope_24020: {
                                                    free(
                                                        *(*CGlobals::S12.offset(Mc_AN as isize))
                                                            .offset(i as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                i += 1;
                                            }
                                        }
                                        free(*CGlobals::S12.offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    Mc_AN += 1;
                                }
                            }
                            free(CGlobals::S12 as *mut ::core::ffi::c_void);
                        }
                    }
                    free(Msize as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_23840: {
                    'port_c_scope_23841: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= CGlobals::Matomnum + CGlobals::MatomnumF {
                            'port_c_scope_23917: {
                                'port_c_scope_23918: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_23933: {
                                            free(
                                                *(*CGlobals::CntCoes.offset(i as isize))
                                                    .offset(j as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        j += 1;
                                    }
                                }
                                free(*CGlobals::CntCoes.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::CntCoes as *mut ::core::ffi::c_void);
                    'port_c_scope_23843: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum + 1 as ::core::ffi::c_int {
                            'port_c_scope_23854: {
                                'port_c_scope_23855: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_23870: {
                                            free(
                                                *(*CGlobals::CntCoes_Species.offset(i as isize))
                                                    .offset(j as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        j += 1;
                                    }
                                }
                                free(*CGlobals::CntCoes_Species.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::CntCoes_Species as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int {
                'port_c_scope_22354: {
                    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                        0 as ::core::ffi::c_int;
                    'port_c_scope_22356: {
                        Mc_AN = 0 as ::core::ffi::c_int;
                        while Mc_AN <= CGlobals::Matomnum {
                            'port_c_scope_23662: {
                                if Mc_AN == 0 as ::core::ffi::c_int {
                                    'port_c_scope_23782: {
                                        Gc_AN = 0 as ::core::ffi::c_int;
                                        tno0 = 1 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_23783: {
                                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                    }
                                }
                                'port_c_scope_23664: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_23679: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_23729: {
                                                    tno1 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_23730: {
                                                    Gh_AN = *(*CGlobals::natn
                                                        .offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                    Hwan = *CGlobals::WhatSpecies
                                                        .offset(Gh_AN as isize);
                                                    tno1 = *CGlobals::Spe_Total_NO
                                                        .offset(Hwan as isize);
                                                }
                                            }
                                            'port_c_scope_23681: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < tno0 {
                                                    'port_c_scope_23700: {
                                                        free(
                                                            *(*(*CGlobals::HVNA
                                                                .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                            .offset(i as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::HVNA.offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        h_AN += 1;
                                    }
                                }
                                free(*CGlobals::HVNA.offset(Mc_AN as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            Mc_AN += 1;
                        }
                    }
                    free(CGlobals::HVNA as *mut ::core::ffi::c_void);
                    'port_c_scope_22358: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 4 as ::core::ffi::c_int {
                            'port_c_scope_23402: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_23404: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN < CGlobals::Matomnum + 2 as ::core::ffi::c_int {
                                        'port_c_scope_23419: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_23545: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                    fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                                }
                                            } else if CGlobals::Matomnum + 1 as ::core::ffi::c_int
                                                <= Mc_AN
                                            {
                                                'port_c_scope_23548: {
                                                    fan = CGlobals::List_YOUSO
                                                        [8 as ::core::ffi::c_int as usize];
                                                    tno0 = CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize];
                                                }
                                            } else {
                                                'port_c_scope_23549: {
                                                    Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                    fan = *CGlobals::FNAN.offset(Gc_AN as isize);
                                                }
                                            }
                                            'port_c_scope_23421: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN < fan + 1 as ::core::ffi::c_int {
                                                    'port_c_scope_23440: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_23498: {
                                                                tno1 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_23499: {
                                                                tno1 = (CGlobals::List_YOUSO[35
                                                                    as ::core::ffi::c_int
                                                                    as usize]
                                                                    + 1 as ::core::ffi::c_int)
                                                                    * (CGlobals::List_YOUSO[35
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                    * CGlobals::List_YOUSO[34
                                                                        as ::core::ffi::c_int
                                                                        as usize];
                                                            }
                                                        }
                                                        'port_c_scope_23442: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_23465: {
                                                                    free(
                                                                        *(*(*(*CGlobals::DS_VNA.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::DS_VNA
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::DS_VNA.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::DS_VNA.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::DS_VNA as *mut ::core::ffi::c_void);
                    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                        'port_c_scope_23126: {
                            'port_c_scope_23127: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 4 as ::core::ffi::c_int {
                                    'port_c_scope_23138: {
                                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                            0 as ::core::ffi::c_int;
                                        'port_c_scope_23140: {
                                            Mc_AN = 0 as ::core::ffi::c_int;
                                            while Mc_AN
                                                < CGlobals::Matomnum + 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_23155: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_23282: {
                                                            Gc_AN = 0 as ::core::ffi::c_int;
                                                            tno0 = 1 as ::core::ffi::c_int;
                                                            fan = *CGlobals::FNAN
                                                                .offset(Gc_AN as isize);
                                                        }
                                                    } else if Mc_AN
                                                        == CGlobals::Matomnum
                                                            + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_23285: {
                                                            fan = CGlobals::List_YOUSO
                                                                [8 as ::core::ffi::c_int as usize];
                                                            tno0 = CGlobals::List_YOUSO
                                                                [7 as ::core::ffi::c_int as usize];
                                                        }
                                                    } else {
                                                        'port_c_scope_23286: {
                                                            Gc_AN = *CGlobals::F_M2G
                                                                .offset(Mc_AN as isize);
                                                            Cwan = *CGlobals::WhatSpecies
                                                                .offset(Gc_AN as isize);
                                                            tno0 = *CGlobals::Spe_Total_CNO
                                                                .offset(Cwan as isize);
                                                            fan = *CGlobals::FNAN
                                                                .offset(Gc_AN as isize);
                                                        }
                                                    }
                                                    'port_c_scope_23157: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN < fan + 1 as ::core::ffi::c_int {
                                                            'port_c_scope_23176: {
                                                                if Mc_AN == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_23234: {
                                                                        tno1 =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_23235: {
                                                                        tno1 = (CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                                                                            + 1 as ::core::ffi::c_int)
                                                                            * (CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                                                                                + 1 as ::core::ffi::c_int)
                                                                            * CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize];
                                                                    }
                                                                }
                                                                'port_c_scope_23178: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno0 {
                                                                        'port_c_scope_23201: {
                                                                            free(
                                                                                *(*(*(*CGlobals::CntDS_VNA.offset(k as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::CntDS_VNA
                                                                        .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::CntDS_VNA.offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        free(*CGlobals::CntDS_VNA.offset(k as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    k += 1;
                                }
                            }
                            free(CGlobals::CntDS_VNA as *mut ::core::ffi::c_void);
                        }
                    }
                    'port_c_scope_22361: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 4 as ::core::ffi::c_int {
                            'port_c_scope_22957: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_22959: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_22974: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_23064: {
                                                    Gc_AN = 0 as ::core::ffi::c_int;
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_23065: {
                                                    Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_22976: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_22995: {
                                                        'port_c_scope_22996: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_23019: {
                                                                    free(
                                                                        *(*(*(*CGlobals::HVNA2.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::HVNA2
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::HVNA2.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(
                                    *CGlobals::HVNA2.offset(k as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::HVNA2 as *mut ::core::ffi::c_void);
                    'port_c_scope_22363: {
                        k = 0 as ::core::ffi::c_int;
                        while k < 4 as ::core::ffi::c_int {
                            'port_c_scope_22762: {
                                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_22764: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_22779: {
                                            if Mc_AN == 0 as ::core::ffi::c_int {
                                                Gc_AN = 0 as ::core::ffi::c_int;
                                            } else {
                                                Gc_AN = *CGlobals::F_M2G.offset(Mc_AN as isize);
                                            }
                                            'port_c_scope_22781: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_22800: {
                                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                                            'port_c_scope_22858: {
                                                                tno0 = 1 as ::core::ffi::c_int;
                                                            }
                                                        } else {
                                                            'port_c_scope_22859: {
                                                                Gh_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(h_AN as isize);
                                                                Hwan = *CGlobals::WhatSpecies
                                                                    .offset(Gh_AN as isize);
                                                                tno0 = *CGlobals::Spe_Total_NO
                                                                    .offset(Hwan as isize);
                                                            }
                                                        }
                                                        'port_c_scope_22802: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno0 {
                                                                'port_c_scope_22825: {
                                                                    free(
                                                                        *(*(*(*CGlobals::HVNA3.offset(k as isize)).offset(Mc_AN as isize))
                                                                            .offset(h_AN as isize))
                                                                            .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::HVNA3
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::HVNA3.offset(k as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(
                                    *CGlobals::HVNA3.offset(k as isize) as *mut ::core::ffi::c_void
                                );
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::HVNA3 as *mut ::core::ffi::c_void);
                    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                        'port_c_scope_22570: {
                            'port_c_scope_22571: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 4 as ::core::ffi::c_int {
                                    'port_c_scope_22582: {
                                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                            0 as ::core::ffi::c_int;
                                        'port_c_scope_22584: {
                                            Mc_AN = 0 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_22599: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        'port_c_scope_22689: {
                                                            Gc_AN = 0 as ::core::ffi::c_int;
                                                            tno0 = 1 as ::core::ffi::c_int;
                                                        }
                                                    } else {
                                                        'port_c_scope_22690: {
                                                            Gc_AN = *CGlobals::F_M2G
                                                                .offset(Mc_AN as isize);
                                                            Cwan = *CGlobals::WhatSpecies
                                                                .offset(Gc_AN as isize);
                                                            tno0 = *CGlobals::Spe_Total_CNO
                                                                .offset(Cwan as isize);
                                                        }
                                                    }
                                                    'port_c_scope_22601: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_22620: {
                                                                'port_c_scope_22621: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno0 {
                                                                        'port_c_scope_22644: {
                                                                            free(
                                                                                *(*(*(*CGlobals::CntHVNA2.offset(k as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::CntHVNA2
                                                                        .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::CntHVNA2.offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        free(*CGlobals::CntHVNA2.offset(k as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    k += 1;
                                }
                            }
                            free(CGlobals::CntHVNA2 as *mut ::core::ffi::c_void);
                        }
                    }
                    if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                        'port_c_scope_22368: {
                            'port_c_scope_22369: {
                                k = 0 as ::core::ffi::c_int;
                                while k < 4 as ::core::ffi::c_int {
                                    'port_c_scope_22380: {
                                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                                            0 as ::core::ffi::c_int;
                                        'port_c_scope_22382: {
                                            Mc_AN = 0 as ::core::ffi::c_int;
                                            while Mc_AN <= CGlobals::Matomnum {
                                                'port_c_scope_22397: {
                                                    if Mc_AN == 0 as ::core::ffi::c_int {
                                                        Gc_AN = 0 as ::core::ffi::c_int;
                                                    } else {
                                                        Gc_AN =
                                                            *CGlobals::F_M2G.offset(Mc_AN as isize);
                                                    }
                                                    'port_c_scope_22399: {
                                                        h_AN = 0 as ::core::ffi::c_int;
                                                        while h_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_22418: {
                                                                if Mc_AN == 0 as ::core::ffi::c_int
                                                                {
                                                                    'port_c_scope_22476: {
                                                                        tno0 =
                                                                            1 as ::core::ffi::c_int;
                                                                    }
                                                                } else {
                                                                    'port_c_scope_22477: {
                                                                        Gh_AN = *(*CGlobals::natn
                                                                            .offset(
                                                                                Gc_AN as isize,
                                                                            ))
                                                                        .offset(h_AN as isize);
                                                                        Hwan =
                                                                            *CGlobals::WhatSpecies
                                                                                .offset(
                                                                                    Gh_AN as isize,
                                                                                );
                                                                        tno0 = *CGlobals::Spe_Total_CNO
                                                                            .offset(Hwan as isize);
                                                                    }
                                                                }
                                                                'port_c_scope_22420: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tno0 {
                                                                        'port_c_scope_22443: {
                                                                            free(
                                                                                *(*(*(*CGlobals::CntHVNA3.offset(k as isize)).offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize) as *mut ::core::ffi::c_void,
                                                                            );
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                                free(
                                                                    *(*(*CGlobals::CntHVNA3
                                                                        .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            h_AN += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::CntHVNA3.offset(k as isize))
                                                            .offset(Mc_AN as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                Mc_AN += 1;
                                            }
                                        }
                                        free(*CGlobals::CntHVNA3.offset(k as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    k += 1;
                                }
                            }
                            free(CGlobals::CntHVNA3 as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
            if CGlobals::Solver == 8 as ::core::ffi::c_int {
                'port_c_scope_22080: {
                    'port_c_scope_22081: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= CGlobals::SpinP_switch {
                            'port_c_scope_22264: {
                                'port_c_scope_22265: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= CGlobals::Matomnum {
                                        'port_c_scope_22280: {
                                            if j == 0 as ::core::ffi::c_int {
                                                'port_c_scope_22298: {
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_22299: {
                                                    Gc_AN = *CGlobals::M2G.offset(j as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            free(
                                                *(*CGlobals::Krylov_U.offset(i as isize))
                                                    .offset(j as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        j += 1;
                                    }
                                }
                                free(*CGlobals::Krylov_U.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::Krylov_U as *mut ::core::ffi::c_void);
                    'port_c_scope_22083: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= CGlobals::SpinP_switch {
                            'port_c_scope_22122: {
                                'port_c_scope_22123: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= CGlobals::Matomnum {
                                        'port_c_scope_22138: {
                                            if j == 0 as ::core::ffi::c_int {
                                                'port_c_scope_22202: {
                                                    tno0 = 1 as ::core::ffi::c_int;
                                                }
                                            } else {
                                                'port_c_scope_22203: {
                                                    Gc_AN = *CGlobals::M2G.offset(j as isize);
                                                    Cwan = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    tno0 = *CGlobals::Spe_Total_NO
                                                        .offset(Cwan as isize);
                                                }
                                            }
                                            'port_c_scope_22140: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *CGlobals::rlmax_EC.offset(j as isize)
                                                    * *CGlobals::EKC_core_size.offset(j as isize)
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_22159: {
                                                        free(
                                                            *(*(*CGlobals::EC_matrix
                                                                .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    k += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::EC_matrix.offset(i as isize))
                                                    .offset(j as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        j += 1;
                                    }
                                }
                                free(*CGlobals::EC_matrix.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::EC_matrix as *mut ::core::ffi::c_void);
                    free(CGlobals::rlmax_EC as *mut ::core::ffi::c_void);
                    free(CGlobals::rlmax_EC2 as *mut ::core::ffi::c_void);
                    free(CGlobals::EKC_core_size as *mut ::core::ffi::c_void);
                    free(CGlobals::scale_rc_EKC as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Solver == 4 as ::core::ffi::c_int {
                'port_c_scope_22013: {
                    'port_c_scope_22014: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                            'port_c_scope_22025: {
                                'port_c_scope_22026: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_22041: {
                                            free(
                                                *(*CGlobals::TRAN_DecMulP.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::TRAN_DecMulP.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::TRAN_DecMulP as *mut ::core::ffi::c_void);
                }
            }
            if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_21718: {
                    'port_c_scope_21719: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < 2 as ::core::ffi::c_int {
                            'port_c_scope_21962: {
                                'port_c_scope_21963: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_21978: {
                                            free(
                                                *(*CGlobals::DecEkin.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::DecEkin.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::DecEkin as *mut ::core::ffi::c_void);
                    'port_c_scope_21721: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < 2 as ::core::ffi::c_int {
                            'port_c_scope_21906: {
                                'port_c_scope_21907: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_21922: {
                                            free(
                                                *(*CGlobals::DecEv.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::DecEv.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::DecEv as *mut ::core::ffi::c_void);
                    'port_c_scope_21723: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < 2 as ::core::ffi::c_int {
                            'port_c_scope_21850: {
                                'port_c_scope_21851: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_21866: {
                                            free(
                                                *(*CGlobals::DecEcon.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::DecEcon.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::DecEcon as *mut ::core::ffi::c_void);
                    'port_c_scope_21725: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < 2 as ::core::ffi::c_int {
                            'port_c_scope_21794: {
                                'port_c_scope_21795: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_21810: {
                                            free(
                                                *(*CGlobals::DecEscc.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::DecEscc.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::DecEscc as *mut ::core::ffi::c_void);
                    'port_c_scope_21727: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < 2 as ::core::ffi::c_int {
                            'port_c_scope_21738: {
                                'port_c_scope_21739: {
                                    Mc_AN = 0 as ::core::ffi::c_int;
                                    while Mc_AN <= CGlobals::Matomnum {
                                        'port_c_scope_21754: {
                                            free(
                                                *(*CGlobals::DecEvdw.offset(spin as isize))
                                                    .offset(Mc_AN as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        Mc_AN += 1;
                                    }
                                }
                                free(*CGlobals::DecEvdw.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::DecEvdw as *mut ::core::ffi::c_void);
                }
            }
        }
    }
    if CGlobals::alloc_first[5 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21626: {
            'port_c_scope_21627: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_21638: {
                        free(*CGlobals::NumOLG.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::NumOLG as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[6 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21425: {
            *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            *CGlobals::SNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
            'port_c_scope_21428: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_21529: {
                        if Mc_AN == 0 as ::core::ffi::c_int {
                            Gc_AN = 0 as ::core::ffi::c_int;
                        } else {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        }
                        'port_c_scope_21531: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_21546: {
                                    free(
                                        *(*CGlobals::RMI1.offset(Mc_AN as isize)).offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::RMI1.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::RMI1 as *mut ::core::ffi::c_void);
            'port_c_scope_21430: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN <= CGlobals::Matomnum {
                    'port_c_scope_21441: {
                        if Mc_AN == 0 as ::core::ffi::c_int {
                            Gc_AN = 0 as ::core::ffi::c_int;
                        } else {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        }
                        'port_c_scope_21443: {
                            i = 0 as ::core::ffi::c_int;
                            while i
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_21458: {
                                    free(
                                        *(*CGlobals::RMI2.offset(Mc_AN as isize)).offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::RMI2.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::RMI2 as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[9 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
        && CGlobals::Solver == 2 as ::core::ffi::c_int
    {
        'port_c_scope_21398: {
            free(CGlobals::EV_S as *mut ::core::ffi::c_void);
            free(CGlobals::IEV_S as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[10 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21383: {
            free(CGlobals::M2G as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[11 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21311: {
            'port_c_scope_21312: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_21356: {
                        free(*CGlobals::Snd_MAN.offset(ID as isize) as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Snd_MAN as *mut ::core::ffi::c_void);
            'port_c_scope_21314: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_21326: {
                        free(*CGlobals::Snd_GAN.offset(ID as isize) as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Snd_GAN as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[12 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21271: {
            'port_c_scope_21272: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_21284: {
                        free(*CGlobals::Rcv_GAN.offset(ID as isize) as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Rcv_GAN as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[13 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21249: {
            free(CGlobals::F_M2G as *mut ::core::ffi::c_void);
            free(CGlobals::S_M2G as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[22 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_21113: {
            'port_c_scope_21114: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_21222: {
                        free(*CGlobals::Pro_Snd_GAtom.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Pro_Snd_GAtom as *mut ::core::ffi::c_void);
            'port_c_scope_21116: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_21192: {
                        free(*CGlobals::Pro_Snd_MAtom.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Pro_Snd_MAtom as *mut ::core::ffi::c_void);
            'port_c_scope_21118: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_21162: {
                        free(*CGlobals::Pro_Snd_LAtom.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Pro_Snd_LAtom as *mut ::core::ffi::c_void);
            'port_c_scope_21120: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_21132: {
                        free(*CGlobals::Pro_Snd_LAtom2.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Pro_Snd_LAtom2 as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_11585: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_21046: {
                'port_c_scope_21047: {
                    j = 0 as ::core::ffi::c_int;
                    while j < *CGlobals::Spe_Total_NO.offset(i as isize) {
                        'port_c_scope_21073: {
                            free(
                                *(*CGlobals::Spe_Trans_Orbital.offset(i as isize))
                                    .offset(j as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::Spe_Trans_Orbital.offset(i as isize) as *mut ::core::ffi::c_void);
                free(*CGlobals::Spe_Specified_Num.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Trans_Orbital as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Specified_Num as *mut ::core::ffi::c_void);
    if CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int {
        'port_c_scope_20763: {
            'port_c_scope_20764: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_20775: {
                        'port_c_scope_20776: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_20791: {
                                    'port_c_scope_20792: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                            .offset(j as isize)
                                        {
                                            'port_c_scope_20811: {
                                                'port_c_scope_20812: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < *CGlobals::Spe_MaxL_Basis
                                                        .offset(i as isize)
                                                        + 1 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_20835: {
                                                            if j <= l {
                                                                'port_c_scope_20954: {
                                                                    Lmax =
                                                                        2 as ::core::ffi::c_int * l;
                                                                }
                                                            } else {
                                                                'port_c_scope_20955: {
                                                                    Lmax = 1 as ::core::ffi::c_int;
                                                                }
                                                            }
                                                            'port_c_scope_20837: {
                                                                m = 0 as ::core::ffi::c_int;
                                                                while m
                                                                    < *(*CGlobals::Spe_Num_Basis
                                                                        .offset(i as isize))
                                                                    .offset(l as isize)
                                                                {
                                                                    'port_c_scope_20864: {
                                                                        'port_c_scope_20865: {
                                                                            n = 0 as ::core::ffi::c_int;
                                                                            while n <= Lmax {
                                                                                'port_c_scope_20896: {
                                                                                    free(
                                                                                        *(*(*(*(*(*CGlobals::Spe_ProductRF_Bessel.offset(i as isize))
                                                                                            .offset(j as isize))
                                                                                            .offset(k as isize))
                                                                                            .offset(l as isize))
                                                                                            .offset(m as isize))
                                                                                            .offset(n as isize) as *mut ::core::ffi::c_void,
                                                                                    );
                                                                                }
                                                                                n += 1;
                                                                            }
                                                                        }
                                                                        free(
                                                                            *(*(*(*(*CGlobals::Spe_ProductRF_Bessel.offset(i as isize))
                                                                                .offset(j as isize))
                                                                                .offset(k as isize))
                                                                                .offset(l as isize))
                                                                                .offset(m as isize) as *mut ::core::ffi::c_void,
                                                                        );
                                                                    }
                                                                    m += 1;
                                                                }
                                                            }
                                                            free(
                                                                *(*(*(*CGlobals::Spe_ProductRF_Bessel
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::Spe_ProductRF_Bessel
                                                        .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::Spe_ProductRF_Bessel.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Spe_ProductRF_Bessel.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Spe_ProductRF_Bessel as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[23 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_20727: {
            free(CGlobals::NE_T_k_op as *mut ::core::ffi::c_void);
            free(CGlobals::NE_KGrids3 as *mut ::core::ffi::c_void);
            free(CGlobals::NE_KGrids2 as *mut ::core::ffi::c_void);
            free(CGlobals::NE_KGrids1 as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
        || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
        || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_20634: {
            'port_c_scope_20635: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20653: {
                        'port_c_scope_20654: {
                            l = 0 as ::core::ffi::c_int;
                            while l < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_20669: {
                                    free(
                                        *(*CGlobals::Hub_U_Basis.offset(i as isize))
                                            .offset(l as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                l += 1;
                            }
                        }
                        free(*CGlobals::Hub_U_Basis.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Hub_U_Basis as *mut ::core::ffi::c_void);
            free(CGlobals::OrbPol_flag as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
    {
        'port_c_scope_20525: {
            'port_c_scope_20526: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20544: {
                        'port_c_scope_20545: {
                            l = 0 as ::core::ffi::c_int;
                            while l < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_20571: {
                                    free(
                                        *(*CGlobals::Hund_J_Basis.offset(i as isize))
                                            .offset(l as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                    free(
                                        *(*CGlobals::Nonzero_UJ.offset(i as isize))
                                            .offset(l as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                l += 1;
                            }
                        }
                        free(*CGlobals::Hund_J_Basis.offset(i as isize) as *mut ::core::ffi::c_void);
                        free(*CGlobals::Nonzero_UJ.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Hund_J_Basis as *mut ::core::ffi::c_void);
            free(CGlobals::Nonzero_UJ as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::dftD_switch == 1 as ::core::ffi::c_int
        && CGlobals::version_dftD == 2 as ::core::ffi::c_int
        && CGlobals::alloc_first[36 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
    {
        'port_c_scope_20443: {
            'port_c_scope_20444: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20488: {
                        free(*CGlobals::C6ij_dftD.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::C6ij_dftD as *mut ::core::ffi::c_void);
            'port_c_scope_20446: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20458: {
                        free(*CGlobals::Rsum_dftD.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Rsum_dftD as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::dftD_switch == 1 as ::core::ffi::c_int
        && CGlobals::version_dftD == 3 as ::core::ffi::c_int
        && CGlobals::alloc_first[37 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
    {
        'port_c_scope_20193: {
            free(CGlobals::maxcn_dftD as *mut ::core::ffi::c_void);
            'port_c_scope_20195: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20397: {
                        free(*CGlobals::r0ab_dftD.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::r0ab_dftD as *mut ::core::ffi::c_void);
            'port_c_scope_20197: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20367: {
                        free(*CGlobals::r2r4ab_dftD.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::r2r4ab_dftD as *mut ::core::ffi::c_void);
            'port_c_scope_20199: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20337: {
                        free(*CGlobals::rcovab_dftD.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::rcovab_dftD as *mut ::core::ffi::c_void);
            'port_c_scope_20201: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_20213: {
                        'port_c_scope_20214: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::SpeciesNum {
                                'port_c_scope_20229: {
                                    'port_c_scope_20230: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 5 as ::core::ffi::c_int {
                                            'port_c_scope_20249: {
                                                'port_c_scope_20250: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < 5 as ::core::ffi::c_int {
                                                        'port_c_scope_20273: {
                                                            free(
                                                                *(*(*(*CGlobals::C6ab_dftD
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::C6ab_dftD.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::C6ab_dftD.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::C6ab_dftD.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::C6ab_dftD as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_19920: {
            if CGlobals::alloc_first[32 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
                'port_c_scope_19923: {
                    'port_c_scope_19924: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_20163: {
                                free(*CGlobals::GridX_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::GridX_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_19926: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_20134: {
                                free(*CGlobals::GridY_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::GridY_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_19928: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_20105: {
                                free(*CGlobals::GridZ_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::GridZ_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_19930: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_20076: {
                                free(*CGlobals::Arho_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::Arho_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_19932: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_20047: {
                                free(*CGlobals::Wt_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::Wt_EH0 as *mut ::core::ffi::c_void);
                    if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                        'port_c_scope_19936: {
                            'port_c_scope_19937: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::SpeciesNum {
                                    'port_c_scope_19948: {
                                        'port_c_scope_19949: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < CGlobals::Max_TGN_EH0 {
                                                'port_c_scope_19964: {
                                                    'port_c_scope_19965: {
                                                        l = 0 as ::core::ffi::c_int;
                                                        while l < *CGlobals::Spe_MaxL_Basis
                                                            .offset(i as isize)
                                                            + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_19984: {
                                                                free(
                                                                    *(*(*CGlobals::Arho_EH0_Orb
                                                                        .offset(i as isize))
                                                                    .offset(k as isize))
                                                                    .offset(l as isize)
                                                                        as *mut ::core::ffi::c_void,
                                                                );
                                                            }
                                                            l += 1;
                                                        }
                                                    }
                                                    free(
                                                        *(*CGlobals::Arho_EH0_Orb
                                                            .offset(i as isize))
                                                        .offset(k as isize)
                                                            as *mut ::core::ffi::c_void,
                                                    );
                                                }
                                                k += 1;
                                            }
                                        }
                                        free(*CGlobals::Arho_EH0_Orb.offset(i as isize)
                                            as *mut ::core::ffi::c_void);
                                    }
                                    i += 1;
                                }
                            }
                            free(CGlobals::Arho_EH0_Orb as *mut ::core::ffi::c_void);
                        }
                    }
                }
            }
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int
    {
        'port_c_scope_19284: {
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_19287: {
                    let mut wan1: ::core::ffi::c_int = 0;
                    let mut l1: ::core::ffi::c_int = 0;
                    let mut l2: ::core::ffi::c_int = 0;
                    let mut l3: ::core::ffi::c_int = 0;
                    let mut pnum: ::core::ffi::c_int = 0;
                    let mut gidx: ::core::ffi::c_int = 0;
                    'port_c_scope_19597: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                            'port_c_scope_19608: {
                                'port_c_scope_19609: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::CWF_fileout_Num {
                                        'port_c_scope_19624: {
                                            if CGlobals::CWF_Guiding_Orbital
                                                == 1 as ::core::ffi::c_int
                                                || CGlobals::CWF_Guiding_Orbital
                                                    == 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_19822: {
                                                    Gc_AN = *CGlobals::CWF_file_Atoms
                                                        .offset(k as isize);
                                                    wan1 = *CGlobals::WhatSpecies
                                                        .offset(Gc_AN as isize);
                                                    pnum = *CGlobals::CWF_Num_predefined
                                                        .offset(wan1 as isize);
                                                }
                                            } else if CGlobals::CWF_Guiding_Orbital
                                                == 3 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_19825: {
                                                    gidx =
                                                        *CGlobals::CWF_file_MOs.offset(k as isize);
                                                    pnum = *CGlobals::Num_CWF_MOs_Group
                                                        .offset(gidx as isize);
                                                }
                                            }
                                            'port_c_scope_19626: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < pnum {
                                                    'port_c_scope_19645: {
                                                        'port_c_scope_19646: {
                                                            l1 = 0 as ::core::ffi::c_int;
                                                            while l1
                                                                < 2 as ::core::ffi::c_int
                                                                    * CGlobals::CWF_Plot_SuperCells
                                                                        [0 as ::core::ffi::c_int
                                                                            as usize]
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_19669: {
                                                                    'port_c_scope_19670: {
                                                                        l2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while l2
                                                                            < 2 as ::core::ffi::c_int
                                                                                * CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize]
                                                                                + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_19698: {
                                                                                'port_c_scope_19699: {
                                                                                    l3 = 0 as ::core::ffi::c_int;
                                                                                    while l3
                                                                                        < 2 as ::core::ffi::c_int
                                                                                            * CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                            + 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_19731: {
                                                                                            free(
                                                                                                *(*(*(*(*(*CGlobals::CWF_Coef.offset(spin as isize))
                                                                                                    .offset(k as isize))
                                                                                                    .offset(p as isize))
                                                                                                    .offset(l1 as isize))
                                                                                                    .offset(l2 as isize))
                                                                                                    .offset(l3 as isize) as *mut ::core::ffi::c_void,
                                                                                            );
                                                                                        }
                                                                                        l3 += 1;
                                                                                    }
                                                                                }
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::CWF_Coef.offset(spin as isize)).offset(k as isize))
                                                                                        .offset(p as isize))
                                                                                        .offset(l1 as isize))
                                                                                        .offset(l2 as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            l2 += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::CWF_Coef.offset(spin as isize)).offset(k as isize))
                                                                            .offset(p as isize))
                                                                            .offset(l1 as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                l1 += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::CWF_Coef
                                                                .offset(spin as isize))
                                                            .offset(k as isize))
                                                            .offset(p as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    p += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::CWF_Coef.offset(spin as isize))
                                                    .offset(k as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        k += 1;
                                    }
                                }
                                free(*CGlobals::CWF_Coef.offset(spin as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            spin += 1;
                        }
                    }
                    free(CGlobals::CWF_Coef as *mut ::core::ffi::c_void);
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_19290: {
                    let mut Gc_AN: ::core::ffi::c_int = 0;
                    let mut wan1: ::core::ffi::c_int = 0;
                    let mut p: ::core::ffi::c_int = 0;
                    let mut spin: ::core::ffi::c_int = 0;
                    let mut l1: ::core::ffi::c_int = 0;
                    let mut l2: ::core::ffi::c_int = 0;
                    let mut l3: ::core::ffi::c_int = 0;
                    let mut pnum: ::core::ffi::c_int = 0;
                    let mut gidx: ::core::ffi::c_int = 0;
                    j = 0 as ::core::ffi::c_int;
                    'port_c_scope_19293: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_19561: {
                                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                                j += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_19294: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::CWF_fileout_Num {
                            'port_c_scope_19306: {
                                if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                    || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_19485: {
                                        Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        pnum = 2 as ::core::ffi::c_int
                                            * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                    }
                                } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                                    'port_c_scope_19488: {
                                        gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                        pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                    }
                                }
                                'port_c_scope_19308: {
                                    p = 0 as ::core::ffi::c_int;
                                    while p < pnum {
                                        'port_c_scope_19323: {
                                            'port_c_scope_19324: {
                                                l1 = 0 as ::core::ffi::c_int;
                                                while l1
                                                    < 2 as ::core::ffi::c_int
                                                        * CGlobals::CWF_Plot_SuperCells
                                                            [0 as ::core::ffi::c_int as usize]
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_19344: {
                                                        'port_c_scope_19345: {
                                                            l2 = 0 as ::core::ffi::c_int;
                                                            while l2
                                                                < 2 as ::core::ffi::c_int
                                                                    * CGlobals::CWF_Plot_SuperCells
                                                                        [1 as ::core::ffi::c_int
                                                                            as usize]
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_19369: {
                                                                    'port_c_scope_19370: {
                                                                        l3 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while l3
                                                                            < 2 as ::core::ffi::c_int
                                                                                * CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_19398: {
                                                                                free(
                                                                                    *(*(*(*(*CGlobals::CWF_Coef_NC.offset(k as isize))
                                                                                        .offset(p as isize))
                                                                                        .offset(l1 as isize))
                                                                                        .offset(l2 as isize))
                                                                                        .offset(l3 as isize) as *mut ::core::ffi::c_void,
                                                                                );
                                                                            }
                                                                            l3 += 1;
                                                                        }
                                                                    }
                                                                    free(
                                                                        *(*(*(*CGlobals::CWF_Coef_NC.offset(k as isize)).offset(p as isize))
                                                                            .offset(l1 as isize))
                                                                            .offset(l2 as isize) as *mut ::core::ffi::c_void,
                                                                    );
                                                                }
                                                                l2 += 1;
                                                            }
                                                        }
                                                        free(
                                                            *(*(*CGlobals::CWF_Coef_NC
                                                                .offset(k as isize))
                                                            .offset(p as isize))
                                                            .offset(l1 as isize)
                                                                as *mut ::core::ffi::c_void,
                                                        );
                                                    }
                                                    l1 += 1;
                                                }
                                            }
                                            free(
                                                *(*CGlobals::CWF_Coef_NC.offset(k as isize))
                                                    .offset(p as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        p += 1;
                                    }
                                }
                                free(*CGlobals::CWF_Coef_NC.offset(k as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            k += 1;
                        }
                    }
                    free(CGlobals::CWF_Coef_NC as *mut ::core::ffi::c_void);
                }
            }
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int {
        'port_c_scope_19087: {
            let mut spinsize: ::core::ffi::c_int = 0;
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                spinsize = 1 as ::core::ffi::c_int;
            } else {
                spinsize = 2 as ::core::ffi::c_int;
            }
            'port_c_scope_19090: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinsize {
                    'port_c_scope_19248: {
                        free(
                            *CGlobals::CWF_Charge.offset(spin as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    spin += 1;
                }
            }
            free(CGlobals::CWF_Charge as *mut ::core::ffi::c_void);
            'port_c_scope_19092: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinsize {
                    'port_c_scope_19218: {
                        free(
                            *CGlobals::CWF_Energy.offset(spin as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    spin += 1;
                }
            }
            free(CGlobals::CWF_Energy as *mut ::core::ffi::c_void);
            'port_c_scope_19094: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19154: {
                        'port_c_scope_19155: {
                            l = 0 as ::core::ffi::c_int;
                            while l < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_19170: {
                                    free(
                                        *(*CGlobals::CWF_Guiding_AO.offset(i as isize))
                                            .offset(l as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                l += 1;
                            }
                        }
                        free(*CGlobals::CWF_Guiding_AO.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::CWF_Guiding_AO as *mut ::core::ffi::c_void);
            free(CGlobals::CWF_Num_predefined as *mut ::core::ffi::c_void);
            if CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int
                && (CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                    || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int)
            {
                'port_c_scope_19099: {
                    free(CGlobals::CWF_file_Atoms as *mut ::core::ffi::c_void);
                }
            } else if CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int
                && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
            {
                'port_c_scope_19102: {
                    free(CGlobals::CWF_file_MOs as *mut ::core::ffi::c_void);
                }
            }
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
    {
        'port_c_scope_18879: {
            'port_c_scope_18880: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Num_CWF_Grouped_Atoms {
                    'port_c_scope_19058: {
                        free(*CGlobals::CWF_Grouped_Atoms.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::CWF_Grouped_Atoms as *mut ::core::ffi::c_void);
            free(CGlobals::CWF_Grouped_Atoms_EachNum as *mut ::core::ffi::c_void);
            let mut gidx: ::core::ffi::c_int = 0;
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_18886: {
                    'port_c_scope_18965: {
                        gidx = 0 as ::core::ffi::c_int;
                        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                            'port_c_scope_18983: {
                                'port_c_scope_18984: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                                        'port_c_scope_18999: {
                                            free(
                                                *(*CGlobals::CWF_Guiding_MOs.offset(gidx as isize))
                                                    .offset(i as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                                free(*CGlobals::CWF_Guiding_MOs.offset(gidx as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            gidx += 1;
                        }
                    }
                    free(CGlobals::CWF_Guiding_MOs as *mut ::core::ffi::c_void);
                    free(CGlobals::Num_CWF_MOs_Group as *mut ::core::ffi::c_void);
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_18889: {
                    'port_c_scope_18890: {
                        gidx = 0 as ::core::ffi::c_int;
                        while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                            'port_c_scope_18909: {
                                'port_c_scope_18910: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize) {
                                        'port_c_scope_18926: {
                                            free(
                                                *(*CGlobals::CWF_Guiding_MOs_NC
                                                    .offset(gidx as isize))
                                                .offset(i as isize)
                                                    as *mut ::core::ffi::c_void,
                                            );
                                        }
                                        i += 1;
                                    }
                                }
                                free(*CGlobals::CWF_Guiding_MOs_NC.offset(gidx as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            gidx += 1;
                        }
                    }
                    free(CGlobals::CWF_Guiding_MOs_NC as *mut ::core::ffi::c_void);
                    free(CGlobals::Num_CWF_MOs_Group as *mut ::core::ffi::c_void);
                }
            }
        }
    }
    'port_c_scope_11598: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_18858: {
                free(*CGlobals::SpeName.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeName as *mut ::core::ffi::c_void);
    'port_c_scope_11600: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_18829: {
                free(*CGlobals::SpeBasis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeBasis as *mut ::core::ffi::c_void);
    'port_c_scope_11602: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_18800: {
                free(*CGlobals::SpeBasisName.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeBasisName as *mut ::core::ffi::c_void);
    'port_c_scope_11604: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_18771: {
                free(*CGlobals::SpeVPS.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SpeVPS as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_AtomicMass as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_MaxL_Basis as *mut ::core::ffi::c_void);
    'port_c_scope_11608: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_18730: {
                free(*CGlobals::Spe_Num_Basis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Num_Basis as *mut ::core::ffi::c_void);
    'port_c_scope_11610: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_18701: {
                free(*CGlobals::Spe_Num_CBasis.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Num_CBasis as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_OpenCore_flag as *mut ::core::ffi::c_void);
    free(CGlobals::Number_of_Electrons_Species as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Spe2Ban as *mut ::core::ffi::c_void);
    free(CGlobals::Species_Top as *mut ::core::ffi::c_void);
    free(CGlobals::Species_End as *mut ::core::ffi::c_void);
    free(CGlobals::F_Snd_Num as *mut ::core::ffi::c_void);
    free(CGlobals::S_Snd_Num as *mut ::core::ffi::c_void);
    free(CGlobals::F_Rcv_Num as *mut ::core::ffi::c_void);
    free(CGlobals::S_Rcv_Num as *mut ::core::ffi::c_void);
    free(CGlobals::F_Snd_Num_WK as *mut ::core::ffi::c_void);
    free(CGlobals::F_Rcv_Num_WK as *mut ::core::ffi::c_void);
    free(CGlobals::F_TopMAN as *mut ::core::ffi::c_void);
    free(CGlobals::S_TopMAN as *mut ::core::ffi::c_void);
    free(CGlobals::Snd_DS_NL_Size as *mut ::core::ffi::c_void);
    free(CGlobals::Rcv_DS_NL_Size as *mut ::core::ffi::c_void);
    free(CGlobals::Snd_HFS_Size as *mut ::core::ffi::c_void);
    free(CGlobals::Rcv_HFS_Size as *mut ::core::ffi::c_void);
    free(CGlobals::VPS_j_dependency as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Snd_Grid_A2B as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Rcv_Grid_A2B as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Snd_Grid_B2C as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Rcv_Grid_B2C as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Snd_Grid_B2D as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Rcv_Grid_B2D as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Snd_Grid_B_AB2CA as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Rcv_Grid_B_AB2CA as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Snd_Grid_B_CA2CB as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Rcv_Grid_B_CA2CB as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Snd_Grid_B_AB2C as *mut ::core::ffi::c_void);
    free(CGlobals::Num_Rcv_Grid_B_AB2C as *mut ::core::ffi::c_void);
    if CGlobals::alloc_first[26 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_18415: {
            'port_c_scope_18416: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18460: {
                        free(*CGlobals::Index_Snd_Grid_A2B.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Snd_Grid_A2B as *mut ::core::ffi::c_void);
            'port_c_scope_18418: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18430: {
                        free(*CGlobals::Index_Rcv_Grid_A2B.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Rcv_Grid_A2B as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[27 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_18311: {
            'port_c_scope_18312: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18388: {
                        free(*CGlobals::Index_Snd_Grid_B2C.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Snd_Grid_B2C as *mut ::core::ffi::c_void);
            'port_c_scope_18314: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18358: {
                        free(*CGlobals::Index_Rcv_Grid_B2C.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Rcv_Grid_B2C as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B2C_S as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B2C_R as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B2C_S as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B2C_R as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[28 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_18207: {
            'port_c_scope_18208: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18284: {
                        free(*CGlobals::Index_Snd_Grid_B_AB2CA.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Snd_Grid_B_AB2CA as *mut ::core::ffi::c_void);
            'port_c_scope_18210: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18254: {
                        free(*CGlobals::Index_Rcv_Grid_B_AB2CA.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Rcv_Grid_B_AB2CA as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B_AB2CA_S as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B_AB2CA_R as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B_AB2CA_S as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B_AB2CA_R as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[31 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_18135: {
            'port_c_scope_18136: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18180: {
                        free(*CGlobals::Index_Snd_Grid_B_AB2C.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Snd_Grid_B_AB2C as *mut ::core::ffi::c_void);
            'port_c_scope_18138: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18150: {
                        free(*CGlobals::Index_Rcv_Grid_B_AB2C.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Rcv_Grid_B_AB2C as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[29 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_18031: {
            'port_c_scope_18032: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18108: {
                        free(*CGlobals::Index_Snd_Grid_B_CA2CB.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Snd_Grid_B_CA2CB as *mut ::core::ffi::c_void);
            'port_c_scope_18034: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18078: {
                        free(*CGlobals::Index_Rcv_Grid_B_CA2CB.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Rcv_Grid_B_CA2CB as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B_CA2CB_S as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B_CA2CB_R as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B_CA2CB_S as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B_CA2CB_R as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[30 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_17926: {
            'port_c_scope_17927: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_18004: {
                        free(*CGlobals::Index_Snd_Grid_B2D.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Snd_Grid_B2D as *mut ::core::ffi::c_void);
            'port_c_scope_17929: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs {
                    'port_c_scope_17973: {
                        free(*CGlobals::Index_Rcv_Grid_B2D.offset(ID as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    ID += 1;
                }
            }
            free(CGlobals::Index_Rcv_Grid_B2D as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B2D_S as *mut ::core::ffi::c_void);
            free(CGlobals::ID_NN_B2D_R as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B2D_S as *mut ::core::ffi::c_void);
            free(CGlobals::GP_B2D_R as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_11648: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_17905: {
                free(*CGlobals::EH0_scaling.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::EH0_scaling as *mut ::core::ffi::c_void);
    'port_c_scope_11650: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_17876: {
                free(*CGlobals::SO_factor.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::SO_factor as *mut ::core::ffi::c_void);
    'port_c_scope_11652: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum + 4 as ::core::ffi::c_int {
            'port_c_scope_17844: {
                free(*CGlobals::Gxyz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Gxyz as *mut ::core::ffi::c_void);
    num = CGlobals::M_GDIIS_HISTORY + 1 as ::core::ffi::c_int;
    'port_c_scope_11655: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_17778: {
                'port_c_scope_17779: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 4 as ::core::ffi::c_int {
                        'port_c_scope_17794: {
                            free(
                                *(*CGlobals::GxyzHistoryIn.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::GxyzHistoryIn.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::GxyzHistoryIn as *mut ::core::ffi::c_void);
    'port_c_scope_11657: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_17718: {
                'port_c_scope_17719: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::atomnum + 4 as ::core::ffi::c_int {
                        'port_c_scope_17734: {
                            free(
                                *(*CGlobals::GxyzHistoryR.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::GxyzHistoryR.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::GxyzHistoryR as *mut ::core::ffi::c_void);
    num = CGlobals::Extrapolated_Charge_History;
    'port_c_scope_11660: {
        i = 0 as ::core::ffi::c_int;
        while i < num {
            'port_c_scope_17684: {
                free(*CGlobals::His_Gxyz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::His_Gxyz as *mut ::core::ffi::c_void);
    'port_c_scope_11662: {
        i = 0 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_17655: {
                free(*CGlobals::atom_Fixed_XYZ.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::atom_Fixed_XYZ as *mut ::core::ffi::c_void);
    'port_c_scope_11664: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::atomnum + 4 as ::core::ffi::c_int {
            'port_c_scope_17623: {
                free(*CGlobals::Cell_Gxyz.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Cell_Gxyz as *mut ::core::ffi::c_void);
    if CGlobals::Solver == 1 as ::core::ffi::c_int
        || CGlobals::Solver == 5 as ::core::ffi::c_int
        || CGlobals::Solver == 6 as ::core::ffi::c_int
        || CGlobals::Solver == 8 as ::core::ffi::c_int
        || CGlobals::Solver == 11 as ::core::ffi::c_int
    {
        'port_c_scope_17574: {
            free(CGlobals::orderN_FNAN as *mut ::core::ffi::c_void);
            free(CGlobals::orderN_SNAN as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::MD_switch == 4 as ::core::ffi::c_int {
        'port_c_scope_17533: {
            'port_c_scope_17534: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int {
                    'port_c_scope_17545: {
                        free(*CGlobals::Hessian.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Hessian as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::MD_switch == 5 as ::core::ffi::c_int {
        'port_c_scope_17492: {
            'port_c_scope_17493: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int {
                    'port_c_scope_17504: {
                        free(*CGlobals::InvHessian.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::InvHessian as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::MD_switch == 6 as ::core::ffi::c_int {
        'port_c_scope_17451: {
            'port_c_scope_17452: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 2 as ::core::ffi::c_int {
                    'port_c_scope_17463: {
                        free(*CGlobals::Hessian.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Hessian as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::MD_switch == 18 as ::core::ffi::c_int {
        'port_c_scope_17410: {
            'port_c_scope_17411: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int * CGlobals::atomnum + 11 as ::core::ffi::c_int {
                    'port_c_scope_17422: {
                        free(*CGlobals::Hessian.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Hessian as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::Constraint_NCS_switch == 2 as ::core::ffi::c_int {
        'port_c_scope_17398: {
            free(CGlobals::InitMagneticMoment as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::LNO_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_17379: {
            free(CGlobals::LNO_Num as *mut ::core::ffi::c_void);
            free(CGlobals::LNOs_Num_predefined as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::MD_switch == 14 as ::core::ffi::c_int {
        'port_c_scope_17353: {
            free(CGlobals::AtomGr as *mut ::core::ffi::c_void);
            free(CGlobals::atnum_AtGr as *mut ::core::ffi::c_void);
            free(CGlobals::Temp_AtGr as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_17237: {
            free(CGlobals::Angle0_Spin as *mut ::core::ffi::c_void);
            free(CGlobals::Angle1_Spin as *mut ::core::ffi::c_void);
            free(CGlobals::InitAngle0_Spin as *mut ::core::ffi::c_void);
            free(CGlobals::InitAngle1_Spin as *mut ::core::ffi::c_void);
            free(CGlobals::Angle0_Orbital as *mut ::core::ffi::c_void);
            free(CGlobals::Angle1_Orbital as *mut ::core::ffi::c_void);
            free(CGlobals::OrbitalMoment as *mut ::core::ffi::c_void);
            free(CGlobals::Constraint_SpinAngle as *mut ::core::ffi::c_void);
            free(CGlobals::InitAngle0_Orbital as *mut ::core::ffi::c_void);
            free(CGlobals::InitAngle1_Orbital as *mut ::core::ffi::c_void);
            'port_c_scope_17248: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                    'port_c_scope_17266: {
                        free(*CGlobals::Orbital_Moment_XYZ.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Orbital_Moment_XYZ as *mut ::core::ffi::c_void);
            free(CGlobals::Constraint_OrbitalAngle as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::Solver == 9 as ::core::ffi::c_int {
        'port_c_scope_17190: {
            free(CGlobals::ON2_zp as *mut ::core::ffi::c_void);
            free(CGlobals::ON2_Rp as *mut ::core::ffi::c_void);
            free(CGlobals::ON2_method as *mut ::core::ffi::c_void);
            free(CGlobals::ON2_zp_f as *mut ::core::ffi::c_void);
            free(CGlobals::ON2_Rp_f as *mut ::core::ffi::c_void);
            free(CGlobals::ON2_method_f as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::Solver == 10 as ::core::ffi::c_int {
        'port_c_scope_15499: {
            'port_c_scope_15500: {
                Gc_AN = 0 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_17133: {
                        free(
                            *CGlobals::natn_onan.offset(Gc_AN as isize) as *mut ::core::ffi::c_void
                        );
                        free(
                            *CGlobals::ncn_onan1.offset(Gc_AN as isize) as *mut ::core::ffi::c_void
                        );
                        free(
                            *CGlobals::ncn_onan2.offset(Gc_AN as isize) as *mut ::core::ffi::c_void
                        );
                        free(
                            *CGlobals::ncn_onan3.offset(Gc_AN as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    Gc_AN += 1;
                }
            }
            free(CGlobals::natn_onan as *mut ::core::ffi::c_void);
            free(CGlobals::ncn_onan1 as *mut ::core::ffi::c_void);
            free(CGlobals::ncn_onan2 as *mut ::core::ffi::c_void);
            free(CGlobals::ncn_onan3 as *mut ::core::ffi::c_void);
            'port_c_scope_15505: {
                i = 0 as ::core::ffi::c_int;
                while i < numprocs {
                    'port_c_scope_17086: {
                        free(*CGlobals::Indx_Rcv_HS_EGAC.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Indx_Rcv_HS_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15507: {
                i = 0 as ::core::ffi::c_int;
                while i < numprocs {
                    'port_c_scope_17057: {
                        free(*CGlobals::Indx_Snd_HS_EGAC.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Indx_Snd_HS_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15509: {
                i = 0 as ::core::ffi::c_int;
                while i < numprocs {
                    'port_c_scope_17028: {
                        free(*CGlobals::Indx_Rcv_GA_EGAC.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Indx_Rcv_GA_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15511: {
                i = 0 as ::core::ffi::c_int;
                while i < numprocs {
                    'port_c_scope_16999: {
                        free(*CGlobals::Indx_Snd_GA_EGAC.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Indx_Snd_GA_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15513: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::EGAC_Num {
                    'port_c_scope_16970: {
                        free(*CGlobals::L2L_ONAN.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::L2L_ONAN as *mut ::core::ffi::c_void);
            'port_c_scope_15515: {
                i = 0 as ::core::ffi::c_int;
                while i < numprocs {
                    'port_c_scope_16941: {
                        free(*CGlobals::Indx_Rcv_DM_EGAC.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Indx_Rcv_DM_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15517: {
                i = 0 as ::core::ffi::c_int;
                while i < numprocs {
                    'port_c_scope_16912: {
                        free(*CGlobals::Indx_Snd_DM_EGAC.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Indx_Snd_DM_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15519: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_16722: {
                        'port_c_scope_16723: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN < CGlobals::Matomnum_EGAC {
                                'port_c_scope_16738: {
                                    Gc_AN = *CGlobals::M2G_EGAC.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                    'port_c_scope_16742: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                            'port_c_scope_16761: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno2 =
                                                    *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                                'port_c_scope_16765: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_16788: {
                                                            free(
                                                                *(*(*(*CGlobals::H_EGAC
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::H_EGAC.offset(spin as isize))
                                                        .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::H_EGAC.offset(spin as isize))
                                            .offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::H_EGAC.offset(spin as isize) as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::H_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15521: {
                Mc_AN = 0 as ::core::ffi::c_int;
                while Mc_AN < CGlobals::Matomnum_EGAC {
                    'port_c_scope_16571: {
                        Gc_AN = *CGlobals::M2G_EGAC.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                        'port_c_scope_16575: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_16590: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                    'port_c_scope_16594: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_16613: {
                                                free(
                                                    *(*(*CGlobals::OLP_EGAC.offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::OLP_EGAC.offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                h_AN += 1;
                            }
                        }
                        free(*CGlobals::OLP_EGAC.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    Mc_AN += 1;
                }
            }
            free(CGlobals::OLP_EGAC as *mut ::core::ffi::c_void);
            let mut job_id: ::core::ffi::c_int = 0;
            let mut job_gid: ::core::ffi::c_int = 0;
            let mut N3: [::core::ffi::c_int; 4] = [0; 4];
            'port_c_scope_15524: {
                job_id = 0 as ::core::ffi::c_int;
                while job_id < CGlobals::EGAC_Num {
                    'port_c_scope_16465: {
                        job_gid = job_id + *CGlobals::EGAC_Top.offset(myid as isize);
                        GN2N_EGAC(job_gid, &raw mut N3 as *mut ::core::ffi::c_int);
                        Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                        'port_c_scope_16469: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::FNAN.offset(Gc_AN as isize)
                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                                + *CGlobals::ONAN.offset(Gc_AN as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_16484: {
                                    free(
                                        *(*CGlobals::RMI1_EGAC.offset(job_id as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::RMI1_EGAC.offset(job_id as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    job_id += 1;
                }
            }
            free(CGlobals::RMI1_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15526: {
                job_id = 0 as ::core::ffi::c_int;
                while job_id < CGlobals::EGAC_Num {
                    'port_c_scope_16359: {
                        job_gid = job_id + *CGlobals::EGAC_Top.offset(myid as isize);
                        GN2N_EGAC(job_gid, &raw mut N3 as *mut ::core::ffi::c_int);
                        Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                        'port_c_scope_16363: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::FNAN.offset(Gc_AN as isize)
                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                                + *CGlobals::ONAN.offset(Gc_AN as isize)
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_16378: {
                                    free(
                                        *(*CGlobals::RMI2_EGAC.offset(job_id as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::RMI2_EGAC.offset(job_id as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    job_id += 1;
                }
            }
            free(CGlobals::RMI2_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15528: {
                spin = 0 as ::core::ffi::c_int;
                while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_16196: {
                        'port_c_scope_16197: {
                            Mc_AN = 0 as ::core::ffi::c_int;
                            while Mc_AN < CGlobals::Matomnum_DM_Snd_EGAC {
                                'port_c_scope_16212: {
                                    Gc_AN = *CGlobals::M2G_DM_Snd_EGAC.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                    'port_c_scope_16216: {
                                        h_AN = 0 as ::core::ffi::c_int;
                                        while h_AN
                                            < *CGlobals::FNAN.offset(Gc_AN as isize)
                                                + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_16236: {
                                                'port_c_scope_16237: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < tno1 {
                                                        'port_c_scope_16260: {
                                                            free(
                                                                *(*(*(*CGlobals::DM_Snd_EGAC
                                                                    .offset(spin as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::DM_Snd_EGAC
                                                        .offset(spin as isize))
                                                    .offset(Mc_AN as isize))
                                                    .offset(h_AN as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            h_AN += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::DM_Snd_EGAC.offset(spin as isize))
                                            .offset(Mc_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                Mc_AN += 1;
                            }
                        }
                        free(*CGlobals::DM_Snd_EGAC.offset(spin as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    spin += 1;
                }
            }
            free(CGlobals::DM_Snd_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::dim_GD_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::dim_IA_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15532: {
                m = 0 as ::core::ffi::c_int;
                while m < CGlobals::DIIS_History_EGAC {
                    'port_c_scope_16126: {
                        'port_c_scope_16127: {
                            job_id = 0 as ::core::ffi::c_int;
                            while job_id < CGlobals::EGAC_Num {
                                'port_c_scope_16143: {
                                    free(
                                        *(*CGlobals::Sigma_EGAC.offset(m as isize))
                                            .offset(job_id as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                job_id += 1;
                            }
                        }
                        free(*CGlobals::Sigma_EGAC.offset(m as isize) as *mut ::core::ffi::c_void);
                    }
                    m += 1;
                }
            }
            free(CGlobals::Sigma_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15534: {
                job_id = 0 as ::core::ffi::c_int;
                while job_id < CGlobals::EGAC_Num + 1 as ::core::ffi::c_int {
                    'port_c_scope_16094: {
                        free(
                            *CGlobals::fGD_EGAC.offset(job_id as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    job_id += 1;
                }
            }
            free(CGlobals::fGD_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15536: {
                job_id = 0 as ::core::ffi::c_int;
                while job_id < CGlobals::EGAC_Num {
                    'port_c_scope_15914: {
                        job_gid = job_id + *CGlobals::EGAC_Top.offset(myid as isize);
                        GN2N_EGAC(job_gid, &raw mut N3 as *mut ::core::ffi::c_int);
                        Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                        'port_c_scope_15920: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_15936: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                    'port_c_scope_15940: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_15959: {
                                                free(
                                                    *(*(*CGlobals::GD_EGAC.offset(job_id as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::GD_EGAC.offset(job_id as isize))
                                            .offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                h_AN += 1;
                            }
                        }
                        free(*CGlobals::GD_EGAC.offset(job_id as isize) as *mut ::core::ffi::c_void);
                    }
                    job_id += 1;
                }
            }
            free(CGlobals::GD_EGAC as *mut ::core::ffi::c_void);
            'port_c_scope_15538: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::Num_GA_EGAC {
                    'port_c_scope_15724: {
                        job_gid = *CGlobals::M2G_JOB_EGAC.offset(k as isize);
                        GN2N_EGAC(job_gid, &raw mut N3 as *mut ::core::ffi::c_int);
                        Gc_AN = N3[1 as ::core::ffi::c_int as usize];
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                        'port_c_scope_15730: {
                            h_AN = 0 as ::core::ffi::c_int;
                            while h_AN
                                <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                    + *CGlobals::SNAN.offset(Gc_AN as isize)
                            {
                                'port_c_scope_15745: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno2 = *CGlobals::Spe_Total_CNO.offset(Hwan as isize);
                                    'port_c_scope_15749: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < tno1 {
                                            'port_c_scope_15769: {
                                                free(
                                                    *(*(*CGlobals::GA_EGAC.offset(k as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            i += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::GA_EGAC.offset(k as isize))
                                            .offset(h_AN as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                h_AN += 1;
                            }
                        }
                        free(*CGlobals::GA_EGAC.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::GA_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_Top as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_End as *mut ::core::ffi::c_void);
            free(CGlobals::Num_Rcv_HS_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::Num_Snd_HS_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::Top_Index_HS_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::Num_Rcv_GA_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::Num_Snd_GA_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::Top_Index_GA_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::Snd_GA_EGAC_Size as *mut ::core::ffi::c_void);
            free(CGlobals::Rcv_GA_EGAC_Size as *mut ::core::ffi::c_void);
            free(CGlobals::Snd_OLP_EGAC_Size as *mut ::core::ffi::c_void);
            free(CGlobals::Rcv_OLP_EGAC_Size as *mut ::core::ffi::c_void);
            free(CGlobals::G2M_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::M2G_DM_Snd_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::G2M_DM_Snd_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::Snd_DM_EGAC_Size as *mut ::core::ffi::c_void);
            free(CGlobals::Rcv_DM_EGAC_Size as *mut ::core::ffi::c_void);
            free(CGlobals::M2G_JOB_EGAC as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_zp as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_Rp as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_method as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_zp_f as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_Rp_f as *mut ::core::ffi::c_void);
            free(CGlobals::EGAC_method_f as *mut ::core::ffi::c_void);
            free(CGlobals::M2G_EGAC as *mut ::core::ffi::c_void);
        }
    }
    'port_c_scope_11677: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::MO_Nkpoint + 1 as ::core::ffi::c_int {
            'port_c_scope_15475: {
                free(*CGlobals::MO_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::MO_kpoint as *mut ::core::ffi::c_void);
    n = 2 as ::core::ffi::c_int * CGlobals::CpyCell + 4 as ::core::ffi::c_int;
    'port_c_scope_11680: {
        i = 0 as ::core::ffi::c_int;
        while i < n {
            'port_c_scope_15409: {
                'port_c_scope_15410: {
                    j = 0 as ::core::ffi::c_int;
                    while j < n {
                        'port_c_scope_15425: {
                            free(*(*CGlobals::ratv.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::ratv.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::ratv as *mut ::core::ffi::c_void);
    'port_c_scope_11682: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
            'port_c_scope_15377: {
                free(*CGlobals::atv.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::atv as *mut ::core::ffi::c_void);
    'port_c_scope_11684: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::TCpyCell + 1 as ::core::ffi::c_int {
            'port_c_scope_15345: {
                free(*CGlobals::atv_ijk.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::atv_ijk as *mut ::core::ffi::c_void);
    'port_c_scope_11686: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_15313: {
                free(*CGlobals::Spe_PAO_XV.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_PAO_XV as *mut ::core::ffi::c_void);
    'port_c_scope_11688: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_15281: {
                free(*CGlobals::Spe_PAO_RV.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_PAO_RV as *mut ::core::ffi::c_void);
    'port_c_scope_11690: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_15249: {
                free(*CGlobals::Spe_Atomic_Den.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Atomic_Den as *mut ::core::ffi::c_void);
    'port_c_scope_11692: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_15217: {
                free(*CGlobals::Spe_Atomic_Den2.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Atomic_Den2 as *mut ::core::ffi::c_void);
    'port_c_scope_11694: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_15119: {
                'port_c_scope_15120: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15135: {
                            'port_c_scope_15136: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_15155: {
                                        free(
                                            *(*(*CGlobals::Spe_PAO_RWF.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            free(
                                *(*CGlobals::Spe_PAO_RWF.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::Spe_PAO_RWF.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_PAO_RWF as *mut ::core::ffi::c_void);
    'port_c_scope_11696: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_15021: {
                'port_c_scope_15022: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15037: {
                            'port_c_scope_15038: {
                                k = 0 as ::core::ffi::c_int;
                                while k < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_15057: {
                                        free(
                                            *(*(*CGlobals::Spe_RF_Bessel.offset(i as isize))
                                                .offset(j as isize))
                                            .offset(k as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            free(
                                *(*CGlobals::Spe_RF_Bessel.offset(i as isize)).offset(j as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        j += 1;
                    }
                }
                free(*CGlobals::Spe_RF_Bessel.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_RF_Bessel as *mut ::core::ffi::c_void);
    'port_c_scope_11698: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_14989: {
                free(*CGlobals::Spe_VPS_XV.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_VPS_XV as *mut ::core::ffi::c_void);
    'port_c_scope_11700: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_14957: {
                free(*CGlobals::Spe_VPS_RV.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_VPS_RV as *mut ::core::ffi::c_void);
    'port_c_scope_11702: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_14925: {
                free(*CGlobals::Spe_Vna.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Vna as *mut ::core::ffi::c_void);
    'port_c_scope_11704: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_14893: {
                free(*CGlobals::Spe_VH_Atom.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_VH_Atom as *mut ::core::ffi::c_void);
    'port_c_scope_11706: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_14861: {
                free(*CGlobals::Spe_Atomic_PCC.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_Atomic_PCC as *mut ::core::ffi::c_void);
    'port_c_scope_11708: {
        so = 0 as ::core::ffi::c_int;
        while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_14763: {
                'port_c_scope_14764: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                        'port_c_scope_14779: {
                            'port_c_scope_14780: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_14799: {
                                        free(
                                            *(*(*CGlobals::Spe_VNL.offset(so as isize))
                                                .offset(i as isize))
                                            .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*(*CGlobals::Spe_VNL.offset(so as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*CGlobals::Spe_VNL.offset(so as isize) as *mut ::core::ffi::c_void);
            }
            so += 1;
        }
    }
    free(CGlobals::Spe_VNL as *mut ::core::ffi::c_void);
    'port_c_scope_11710: {
        so = 0 as ::core::ffi::c_int;
        while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_14700: {
                'port_c_scope_14701: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                        'port_c_scope_14716: {
                            free(
                                *(*CGlobals::Spe_VNLE.offset(so as isize)).offset(i as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        i += 1;
                    }
                }
                free(*CGlobals::Spe_VNLE.offset(so as isize) as *mut ::core::ffi::c_void);
            }
            so += 1;
        }
    }
    free(CGlobals::Spe_VNLE as *mut ::core::ffi::c_void);
    'port_c_scope_11712: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
            'port_c_scope_14668: {
                free(*CGlobals::Spe_VPS_List.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(CGlobals::Spe_VPS_List as *mut ::core::ffi::c_void);
    'port_c_scope_11714: {
        so = 0 as ::core::ffi::c_int;
        while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
            'port_c_scope_14566: {
                'port_c_scope_14567: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                        'port_c_scope_14583: {
                            'port_c_scope_14584: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize]
                                    + 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_14603: {
                                        free(
                                            *(*(*CGlobals::Spe_NLRF_Bessel.offset(so as isize))
                                                .offset(i as isize))
                                            .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(
                                *(*CGlobals::Spe_NLRF_Bessel.offset(so as isize)).offset(i as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        i += 1;
                    }
                }
                free(*CGlobals::Spe_NLRF_Bessel.offset(so as isize) as *mut ::core::ffi::c_void);
            }
            so += 1;
        }
    }
    free(CGlobals::Spe_NLRF_Bessel as *mut ::core::ffi::c_void);
    if CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int {
        'port_c_scope_14244: {
            'port_c_scope_14245: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14462: {
                        'port_c_scope_14463: {
                            L = 0 as ::core::ffi::c_int;
                            while L < CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_14478: {
                                    'port_c_scope_14479: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [34 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_14498: {
                                                free(
                                                    *(*(*CGlobals::Projector_VNA
                                                        .offset(i as isize))
                                                    .offset(L as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::Projector_VNA.offset(i as isize))
                                            .offset(L as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                L += 1;
                            }
                        }
                        free(
                            *CGlobals::Projector_VNA.offset(i as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    i += 1;
                }
            }
            free(CGlobals::Projector_VNA as *mut ::core::ffi::c_void);
            'port_c_scope_14247: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14396: {
                        'port_c_scope_14397: {
                            L = 0 as ::core::ffi::c_int;
                            while L < CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_14412: {
                                    free(
                                        *(*CGlobals::VNA_proj_ene.offset(i as isize))
                                            .offset(L as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                L += 1;
                            }
                        }
                        free(*CGlobals::VNA_proj_ene.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::VNA_proj_ene as *mut ::core::ffi::c_void);
            'port_c_scope_14249: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14294: {
                        'port_c_scope_14295: {
                            L = 0 as ::core::ffi::c_int;
                            while L < CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                                + 1 as ::core::ffi::c_int
                            {
                                'port_c_scope_14310: {
                                    'port_c_scope_14311: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [34 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_14331: {
                                                free(
                                                    *(*(*CGlobals::Spe_VNA_Bessel
                                                        .offset(i as isize))
                                                    .offset(L as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::Spe_VNA_Bessel.offset(i as isize))
                                            .offset(L as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                L += 1;
                            }
                        }
                        free(*CGlobals::Spe_VNA_Bessel.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Spe_VNA_Bessel as *mut ::core::ffi::c_void);
            'port_c_scope_14251: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14262: {
                        free(*CGlobals::Spe_CrudeVNA_Bessel.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Spe_CrudeVNA_Bessel as *mut ::core::ffi::c_void);
        }
    }
    if (CGlobals::Solver == 2 as ::core::ffi::c_int
        || CGlobals::Solver == 3 as ::core::ffi::c_int
        || CGlobals::Solver == 7 as ::core::ffi::c_int)
        && CGlobals::MO_fileout == 1 as ::core::ffi::c_int
    {
        'port_c_scope_13905: {
            'port_c_scope_13906: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14100: {
                        'port_c_scope_14101: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 2 as ::core::ffi::c_int {
                                'port_c_scope_14116: {
                                    'port_c_scope_14117: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::List_YOUSO
                                            [31 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_14136: {
                                                'port_c_scope_14137: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < CGlobals::List_YOUSO
                                                        [1 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_14160: {
                                                            free(
                                                                *(*(*(*CGlobals::HOMOs_Coef
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::HOMOs_Coef.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::HOMOs_Coef.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::HOMOs_Coef.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::HOMOs_Coef as *mut ::core::ffi::c_void);
            'port_c_scope_13908: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13967: {
                        'port_c_scope_13968: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 2 as ::core::ffi::c_int {
                                'port_c_scope_13983: {
                                    'port_c_scope_13984: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::List_YOUSO
                                            [32 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_14003: {
                                                'port_c_scope_14004: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < CGlobals::List_YOUSO
                                                        [1 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_14027: {
                                                            free(
                                                                *(*(*(*CGlobals::LUMOs_Coef
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize)
                                                                    as *mut ::core::ffi::c_void,
                                                            );
                                                        }
                                                        l += 1;
                                                    }
                                                }
                                                free(
                                                    *(*(*CGlobals::LUMOs_Coef.offset(i as isize))
                                                        .offset(j as isize))
                                                    .offset(k as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            k += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::LUMOs_Coef.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::LUMOs_Coef.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::LUMOs_Coef as *mut ::core::ffi::c_void);
            free(CGlobals::Bulk_Num_HOMOs as *mut ::core::ffi::c_void);
            free(CGlobals::Bulk_Num_LUMOs as *mut ::core::ffi::c_void);
            'port_c_scope_13912: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13923: {
                        free(*CGlobals::Bulk_HOMO.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Bulk_HOMO as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::CntOrb_fileout == 1 as ::core::ffi::c_int {
        'port_c_scope_13893: {
            free(CGlobals::CntOrb_Atoms as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::empty_occupation_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_13874: {
            free(CGlobals::empty_occupation_spin as *mut ::core::ffi::c_void);
            free(CGlobals::empty_occupation_orbital as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_13740: {
            free(CGlobals::Band_N_perpath as *mut ::core::ffi::c_void);
            'port_c_scope_13742: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_13814: {
                        'port_c_scope_13815: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_13830: {
                                    free(
                                        *(*CGlobals::Band_kpath.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Band_kpath.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Band_kpath as *mut ::core::ffi::c_void);
            'port_c_scope_13744: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_13755: {
                        'port_c_scope_13756: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_13771: {
                                    free(
                                        *(*CGlobals::Band_kname.offset(i as isize))
                                            .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Band_kname.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Band_kname as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[25 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_13638: {
            'port_c_scope_13639: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13713: {
                        free(*CGlobals::Wannier_Select_Matrix.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_Select_Matrix as *mut ::core::ffi::c_void);
            'port_c_scope_13641: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13652: {
                        'port_c_scope_13653: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *CGlobals::Wannier_Num_Pro.offset(i as isize) {
                                'port_c_scope_13668: {
                                    free(
                                        *(*CGlobals::Wannier_Projector_Hybridize_Matrix
                                            .offset(i as isize))
                                        .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(
                            *CGlobals::Wannier_Projector_Hybridize_Matrix.offset(i as isize)
                                as *mut ::core::ffi::c_void,
                        );
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_Projector_Hybridize_Matrix as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[24 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_13267: {
            'port_c_scope_13268: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13611: {
                        free(*CGlobals::Wannier_ProSpeName.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_ProSpeName as *mut ::core::ffi::c_void);
            'port_c_scope_13270: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13582: {
                        free(*CGlobals::Wannier_ProName.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_ProName as *mut ::core::ffi::c_void);
            'port_c_scope_13272: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13553: {
                        free(*CGlobals::Wannier_Pos.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_Pos as *mut ::core::ffi::c_void);
            'port_c_scope_13274: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13524: {
                        free(*CGlobals::Wannier_X_Direction.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_X_Direction as *mut ::core::ffi::c_void);
            'port_c_scope_13276: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13495: {
                        free(*CGlobals::Wannier_Z_Direction.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_Z_Direction as *mut ::core::ffi::c_void);
            free(CGlobals::Wannier_Num_Pro as *mut ::core::ffi::c_void);
            'port_c_scope_13279: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13460: {
                        free(*CGlobals::Wannier_NumL_Pro.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_NumL_Pro as *mut ::core::ffi::c_void);
            free(CGlobals::WannierPro2SpeciesNum as *mut ::core::ffi::c_void);
            'port_c_scope_13282: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_13426: {
                        free(
                            *CGlobals::Wannier_Guide.offset(i as isize) as *mut ::core::ffi::c_void
                        );
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_Guide as *mut ::core::ffi::c_void);
            'port_c_scope_13284: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13397: {
                        free(*CGlobals::Wannier_Euler_Rotation_Angle.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_Euler_Rotation_Angle as *mut ::core::ffi::c_void);
            'port_c_scope_13286: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13304: {
                        'port_c_scope_13305: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_13320: {
                                    'port_c_scope_13321: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l < 2 as ::core::ffi::c_int * j
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_13340: {
                                                free(
                                                    *(*(*CGlobals::Wannier_RotMat_for_Real_Func
                                                        .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(l as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            l += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::Wannier_RotMat_for_Real_Func
                                            .offset(i as isize))
                                        .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*CGlobals::Wannier_RotMat_for_Real_Func.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::Wannier_RotMat_for_Real_Func as *mut ::core::ffi::c_void);
            free(CGlobals::Wannier_ProName2Num as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::NBO_switch != 0 as ::core::ffi::c_int {
        'port_c_scope_12848: {
            free(CGlobals::NBO_FCenter as *mut ::core::ffi::c_void);
            free(CGlobals::Num_NHOs as *mut ::core::ffi::c_void);
            'port_c_scope_12851: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NAO_Nkpoint + 1 as ::core::ffi::c_int {
                    'port_c_scope_13228: {
                        free(*CGlobals::NAO_kpoint.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::NAO_kpoint as *mut ::core::ffi::c_void);
            free(CGlobals::rlmax_EC_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::rlmax_EC2_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::EKC_core_size_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::F_Snd_Num_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::S_Snd_Num_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::F_Rcv_Num_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::S_Rcv_Num_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::F_TopMAN_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::S_TopMAN_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::F_G2M_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::S_G2M_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::Snd_HFS_Size_NAO as *mut ::core::ffi::c_void);
            free(CGlobals::Rcv_HFS_Size_NAO as *mut ::core::ffi::c_void);
            'port_c_scope_12866: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_13061: {
                        'port_c_scope_13062: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::Size_Total_Matrix {
                                'port_c_scope_13077: {
                                    'port_c_scope_13078: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= CGlobals::atomnum {
                                            'port_c_scope_13097: {
                                                free(
                                                    *(*(*CGlobals::NHOs_Coef.offset(k as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::NHOs_Coef.offset(k as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::NHOs_Coef.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::NHOs_Coef as *mut ::core::ffi::c_void);
            'port_c_scope_12868: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_12972: {
                        'port_c_scope_12973: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::Size_Total_Matrix {
                                'port_c_scope_12988: {
                                    'port_c_scope_12989: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= CGlobals::atomnum {
                                            'port_c_scope_13008: {
                                                free(
                                                    *(*(*CGlobals::NBOs_Coef_b.offset(k as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::NBOs_Coef_b.offset(k as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::NBOs_Coef_b.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::NBOs_Coef_b as *mut ::core::ffi::c_void);
            'port_c_scope_12870: {
                k = 0 as ::core::ffi::c_int;
                while k <= CGlobals::SpinP_switch {
                    'port_c_scope_12881: {
                        'port_c_scope_12882: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::Size_Total_Matrix {
                                'port_c_scope_12898: {
                                    'port_c_scope_12899: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= CGlobals::atomnum {
                                            'port_c_scope_12918: {
                                                free(
                                                    *(*(*CGlobals::NBOs_Coef_a.offset(k as isize))
                                                        .offset(i as isize))
                                                    .offset(j as isize)
                                                        as *mut ::core::ffi::c_void,
                                                );
                                            }
                                            j += 1;
                                        }
                                    }
                                    free(
                                        *(*CGlobals::NBOs_Coef_a.offset(k as isize))
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                i += 1;
                            }
                        }
                        free(*CGlobals::NBOs_Coef_a.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(CGlobals::NBOs_Coef_a as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::alloc_first[8 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
        'port_c_scope_12746: {
            'port_c_scope_12747: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_12821: {
                        free(*CGlobals::natn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    ct_AN += 1;
                }
            }
            free(CGlobals::natn as *mut ::core::ffi::c_void);
            'port_c_scope_12749: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_12792: {
                        free(*CGlobals::ncn.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    ct_AN += 1;
                }
            }
            free(CGlobals::ncn as *mut ::core::ffi::c_void);
            'port_c_scope_12751: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_12762: {
                        free(*CGlobals::Dis.offset(ct_AN as isize) as *mut ::core::ffi::c_void);
                    }
                    ct_AN += 1;
                }
            }
            free(CGlobals::Dis as *mut ::core::ffi::c_void);
        }
    }
    free(CGlobals::NormK as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Atom_Cut1 as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Core_Charge as *mut ::core::ffi::c_void);
    free(CGlobals::TGN_EH0 as *mut ::core::ffi::c_void);
    free(CGlobals::dv_EH0 as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Num_Mesh_VPS as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Num_Mesh_PAO as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Total_VPS_Pro as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Num_RVPS as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_PAO_LMAX as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_PAO_Mul as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_WhatAtom as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Total_NO as *mut ::core::ffi::c_void);
    free(CGlobals::Spe_Total_CNO as *mut ::core::ffi::c_void);
    free(CGlobals::FNAN as *mut ::core::ffi::c_void);
    free(CGlobals::SNAN as *mut ::core::ffi::c_void);
    free(CGlobals::ONAN as *mut ::core::ffi::c_void);
    free(CGlobals::zp as *mut ::core::ffi::c_void);
    free(CGlobals::Ep as *mut ::core::ffi::c_void);
    free(CGlobals::Rp as *mut ::core::ffi::c_void);
    if CGlobals::Solver == 11 as ::core::ffi::c_int {
        'port_c_scope_12607: {
            free(CGlobals::FNAN_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::SNAN_DCLNO as *mut ::core::ffi::c_void);
        }
    }
    free(CGlobals::InitN_USpin as *mut ::core::ffi::c_void);
    free(CGlobals::InitN_DSpin as *mut ::core::ffi::c_void);
    free(CGlobals::WhatSpecies as *mut ::core::ffi::c_void);
    free(CGlobals::GridN_Atom as *mut ::core::ffi::c_void);
    free(CGlobals::RNUM as *mut ::core::ffi::c_void);
    free(CGlobals::RNUM2 as *mut ::core::ffi::c_void);
    free(CGlobals::G2ID as *mut ::core::ffi::c_void);
    free(CGlobals::F_G2M as *mut ::core::ffi::c_void);
    free(CGlobals::S_G2M as *mut ::core::ffi::c_void);
    free(CGlobals::time_per_atom as *mut ::core::ffi::c_void);
    if CGlobals::atomnum <= numprocs && CGlobals::Solver == 11 as ::core::ffi::c_int {
        'port_c_scope_12337: {
            let mut numprocs0: ::core::ffi::c_int = 0;
            let mut numprocs1: ::core::ffi::c_int = 0;
            MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs0);
            MPI_Comm_size(
                *CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize),
                &raw mut numprocs1,
            );
            if CGlobals::Num_Comm_World2_DCLNO <= numprocs1 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize)
                        as *mut MPI_Comm,
                );
            }
            if CGlobals::Num_Comm_World1_DCLNO <= numprocs0 {
                MPI_Comm_free(
                    CGlobals::MPI_CommWD1_DCLNO.offset(CGlobals::myworld1_DCLNO as isize)
                        as *mut MPI_Comm,
                );
            }
            free(CGlobals::NPROCS_ID1_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World1_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD1_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID1_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::MPI_CommWD1_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_ID2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::MPI_CommWD2_DCLNO as *mut ::core::ffi::c_void);
            CGlobals::alloc_first[35 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::Solver == 11 as ::core::ffi::c_int {
        'port_c_scope_12340: {
            let mut numprocs1: ::core::ffi::c_int = 0;
            MPI_Comm_free(
                CGlobals::MPI_CommWD2_DCLNO.offset(CGlobals::myworld2_DCLNO as isize)
                    as *mut MPI_Comm,
            );
            free(CGlobals::NPROCS_ID2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::NPROCS_WD2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::Comm_World_StartID2_DCLNO as *mut ::core::ffi::c_void);
            free(CGlobals::MPI_CommWD2_DCLNO as *mut ::core::ffi::c_void);
            CGlobals::alloc_first[35 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    }
    if CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_12297: {
            free(CGlobals::COHP_AtomA as *mut ::core::ffi::c_void);
            free(CGlobals::COHP_AtomB as *mut ::core::ffi::c_void);
            free(CGlobals::COHP_CellB1 as *mut ::core::ffi::c_void);
            free(CGlobals::COHP_CellB2 as *mut ::core::ffi::c_void);
            free(CGlobals::COHP_CellB3 as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::LNAO_calc_flag == 1 as ::core::ffi::c_int
        && CGlobals::alloc_first[38 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
    {
        'port_c_scope_12100: {
            free(CGlobals::LNAO_Atoms as *mut ::core::ffi::c_void);
            'port_c_scope_12102: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::LNAO_num {
                    'port_c_scope_12231: {
                        'port_c_scope_12232: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_12247: {
                                    free(
                                        *(*CGlobals::LNAO_coes.offset(p as isize))
                                            .offset(spin as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                spin += 1;
                            }
                        }
                        free(*CGlobals::LNAO_coes.offset(p as isize) as *mut ::core::ffi::c_void);
                    }
                    p += 1;
                }
            }
            free(CGlobals::LNAO_coes as *mut ::core::ffi::c_void);
            'port_c_scope_12104: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::LNAO_num {
                    'port_c_scope_12174: {
                        'port_c_scope_12175: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_12190: {
                                    free(
                                        *(*CGlobals::LNAO_pops.offset(p as isize))
                                            .offset(spin as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                spin += 1;
                            }
                        }
                        free(*CGlobals::LNAO_pops.offset(p as isize) as *mut ::core::ffi::c_void);
                    }
                    p += 1;
                }
            }
            free(CGlobals::LNAO_pops as *mut ::core::ffi::c_void);
            'port_c_scope_12106: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::LNAO_num {
                    'port_c_scope_12117: {
                        'port_c_scope_12118: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_12133: {
                                    free(
                                        *(*CGlobals::LNAO_H.offset(p as isize))
                                            .offset(spin as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                spin += 1;
                            }
                        }
                        free(*CGlobals::LNAO_H.offset(p as isize) as *mut ::core::ffi::c_void);
                    }
                    p += 1;
                }
            }
            free(CGlobals::LNAO_H as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::LNBO_calc_flag == 1 as ::core::ffi::c_int
        && CGlobals::alloc_first[39 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int
    {
        'port_c_scope_11796: {
            'port_c_scope_11797: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::LNBO_num {
                    'port_c_scope_12067: {
                        free(*CGlobals::LNBO_Atoms.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(CGlobals::LNBO_Atoms as *mut ::core::ffi::c_void);
            CGlobals::LNBO_coes = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::LNBO_num as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11800: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::LNBO_num {
                    'port_c_scope_11973: {
                        let fresh0 = &raw mut *CGlobals::LNBO_coes.offset(p as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_11975: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_11979: {
                                    let fresh1 = &raw mut *(*CGlobals::LNBO_coes
                                        .offset(p as isize))
                                    .offset(spin as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            )
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            )
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                spin += 1;
                            }
                        }
                    }
                    p += 1;
                }
            }
            CGlobals::LNBO_pops = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::LNBO_num as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11802: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::LNBO_num {
                    'port_c_scope_11892: {
                        let fresh2 = &raw mut *CGlobals::LNBO_pops.offset(p as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_11894: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_11898: {
                                    let fresh3 = &raw mut *(*CGlobals::LNBO_pops
                                        .offset(p as isize))
                                    .offset(spin as isize);
                                    *fresh3 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            )
                                            .wrapping_mul(2 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                spin += 1;
                            }
                        }
                    }
                    p += 1;
                }
            }
            CGlobals::LNBO_H = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::LNBO_num as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11804: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::LNBO_num {
                    'port_c_scope_11808: {
                        let fresh4 = &raw mut *CGlobals::LNBO_H.offset(p as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_11810: {
                            spin = 0 as ::core::ffi::c_int;
                            while spin <= CGlobals::SpinP_switch {
                                'port_c_scope_11814: {
                                    let fresh5 = &raw mut *(*CGlobals::LNBO_H.offset(p as isize))
                                        .offset(spin as isize);
                                    *fresh5 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            )
                                            .wrapping_mul(2 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                spin += 1;
                            }
                        }
                    }
                    p += 1;
                }
            }
        }
    }
    if CGlobals::XC_switch == 4 as ::core::ffi::c_int {
        'port_c_scope_11762: {
            free(CGlobals::SVals_Coulomb as *mut ::core::ffi::c_void);
            free(CGlobals::SVecs_U_Coulomb as *mut ::core::ffi::c_void);
            free(CGlobals::SVecs_V_Coulomb as *mut ::core::ffi::c_void);
            free(CGlobals::qgrid_Rec_Coulomb as *mut ::core::ffi::c_void);
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn array1() {}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut mpi_comm_level1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_COMM_WORLD1: MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut SpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasis: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeBasisName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut SpeVPS: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_AtomicMass: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_MaxL_Basis: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Basis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_CBasis: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EH0_scaling: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hund_J_Basis: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Nonzero_UJ: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Coulomb_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut AMF_Array: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_j_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Bessel_h_Array0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbPol_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryIn: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GxyzHistoryR: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut His_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atom_Fixed_XYZ: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Gxyz: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_USpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitN_DSpin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitMagneticMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Spin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Angle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OrbitalMoment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_SpinAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle0_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InitAngle1_Orbital: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbital_Moment_XYZ: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_OrbitalAngle: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WhatSpecies: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridN_Atom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NormK: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atom_Cut1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Core_Charge: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TGN_EH0: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dv_EH0: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_VPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_Mesh_PAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_VPS_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Num_RVPS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_LMAX: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_Mul: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_WhatAtom: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_NO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Total_CNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ONAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut natn_onan: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arho_EH0_Orb: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wt_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut atv: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ratv: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atv_ijk: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_Den2: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_PAO_RWF: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_RF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_XV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_RV: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Vna: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VH_Atom: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Atomic_PCC: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNL: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNLE: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VPS_List: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_NLRF_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GListTAtoms2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MGridListAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ADensity_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PCCDensity_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vxc_Grid_D: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RefVxc_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VEF_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dVHart_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Density_Periodic_Grid_B: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vpot_Grid_B: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ReVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ImVKSk: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ReVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Residual_ImVKSk: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut COrbs_Grid: *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut Orbs_Grid_FNAN: *mut *mut *mut *mut Type_Orbs_Grid;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_AO: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Num_predefined: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_file_MOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Coef: *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_MOs_Group: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_MOs: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Charge: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iCntHNL: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHCH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_L: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_p: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_CH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOLP: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntH: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HisH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH1: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualH2: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Hub: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iHNL0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_NL: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_Zeeman_NCO: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TRAN_DecMulP: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM0: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iParDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Partial_DM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_onsite: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut v_eff: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NC_OcpN: *mut *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut NC_v_eff: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iResidualDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PDM: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iDM: *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut S12: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumOLG: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RNUM2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_T_k_op: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut LUMOs_Coef: *mut *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Specified_Num: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Trans_Orbital: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_OpenCore_flag: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_Spe2Ban: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_HOMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_Num_LUMOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Bulk_HOMO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntCoes_Species: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut IEV_S: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut VPS_j_dependency: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Projector_VNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_proj_ene: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_VNA_Bessel: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_CrudeVNA_Bessel: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Spe_ProductRF_Bessel:
            *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut CntDS_VNA: *mut *mut *mut *mut *mut Type_DS_VNA;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut HVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA2: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CntHVNA3: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Krylov_U: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut First_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Second_Moment_EC: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut EC_matrix: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scale_rc_EKC: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut InvHessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hessian: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEkin: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEv: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEcon: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEscc: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DecEvdw: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_spin: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_orbital: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut QAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO1_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut QAO2_coes: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut pre_spin_moment: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_XMCD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut GL_NormK: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Symbol: [[::core::ffi::c_char; 4]; 104];
    }
    unsafe extern "C" {
        pub(super) static mut Atom_Weight: [::core::ffi::c_double; 104];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut init_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Stress_Tensor: [::core::ffi::c_double; 9];
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Number_of_Electrons_Species: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut dipole_moment: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Volume: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uvdw: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomenty: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentAngle1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ScaleSize: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Pin: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Ptot: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterX: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_Step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Theta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Restart_Spin_Angle_Phi: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_EvsLattice_flag: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut MD_OutABC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PresW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempTol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NPT_WV_F0: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut LatticeRestriction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Temp_AtGr: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNOs_Num_predefined_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut coordinates_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unitvector_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Simple_InitCnt: [::core::ffi::c_int; 10];
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_OK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Extrapolated_Charge_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_Kgrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_save: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FT_files_read: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Spring_Const: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Max_Grid_Index_D: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cell_Fixed_XYZ: [[::core::ffi::c_int; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CompTime: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut filepath: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut command: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut ref_diff_charge_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut restart_filename: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut DFT_DATA_PATH: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut Oopt_NormD: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_V: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_file: [::core::ffi::c_char; 500];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_gs_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xanes_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HOMO_XANES: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ChemP_XANES: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut xanes_energy_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmcd_calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cal_partial_charge: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ene_win_partial_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_UnitCell: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Band_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Band_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Num_Mesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DosGauss_Width: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Erange: [::core::ffi::c_double; 2];
    }
    unsafe extern "C" {
        pub(super) static mut Dos_Kgrid: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut fermisurfer_output: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut E_Field: [::core::ffi::c_double; 3];
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ON2_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_HS_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_DM_Snd_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GD_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut GA_EGAC: *mut *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Sigma_EGAC: *mut *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut fGD_EGAC: *mut *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_spawn_stream: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Func_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Outer_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Inner_Window_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Initial_Guess: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_unit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Kinds_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Wannier_Template_Projectors: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_MaxShells: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Minimizing_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProSpeName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_NumL_Pro: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut WannierPro2SpeciesNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_Int_Bands: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Draw_MLWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_SCF_Max_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Scheme: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_Steps: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Secant_StepLength: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Min_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Euler_Rotation_Angle: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_RotMat_for_Real_Func:
            *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Select_Matrix: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Projector_Hybridize_Matrix:
            *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Bottom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange_Top: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_kBT1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_smearing_bound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier90_CWF_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nrank_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ng1_Rec_Coulomb: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut xmin_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut xmax_Rec_Coulomb: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_cut: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut lambda: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID1_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD1_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut myworld1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World1_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_ID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NPROCS_WD2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Comm_World_StartID2_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_CommWD2_DCLNO: *mut MPI_Comm;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_only: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NBO_FCenter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_FCenter: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_NHOs: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NHO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_NBO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NHO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCell_Switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Occ_or_Ryd: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_SmallCellFrac: [[::core::ffi::c_double; 3]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut NAO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2ID: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_WK: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_DS_NL_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_MAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_GAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_MAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pro_Snd_LAtom2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_A2B: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_A2B: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B2D: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B2D: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2CA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Snd_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_AB2C: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_Grid_B_CA2CB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2CA: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_AB2C: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Snd_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Index_Rcv_Grid_B_CA2CB: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_AB2CA_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B_CA2CB_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2C_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ID_NN_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_S: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GP_B2D_R: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut time_per_atom: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_SNAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Cells0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_AB2C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Snd_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B_CA2CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_direction: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut iESM: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut V_ESM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_position: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_height: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_buffer_range: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Force: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Arti_Grad: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dftD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unit_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxn_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut beta_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scal6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RvdW_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut C6ij_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Rsum_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut version_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD3_damp_dftD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut alp8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r0ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut r2r4ab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut cncut_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut maxcn_dftD: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut C6ab_dftD: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcov_dftD: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcovab_dftD: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_abc: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_origin: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_mapN2n: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_electronic_band: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_nkpts: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_kpoint_name: *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_path_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_Nkpath: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_N_perpath: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kpath: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UnfoldBand_kname: *mut *mut *mut ::core::ffi::c_char;
    }
    unsafe extern "C" {
        pub(super) static mut flag_unfold_origin: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut np_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut descS2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF1: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF2: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF4: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF5: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut scf_convergence_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Global_Cnt_kind: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_freq_grid_number: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_unoccupied_state: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Shift_ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_approach: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_printk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut iH_all: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpox_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoy_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLPpoz_all: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MME_allorb: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Coef_NC: *mut *mut *mut *mut *mut *mut dcomplex;
    }
    #[no_mangle]
    pub static mut CWF_Guiding_MOs_NC: *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut dcomplex>() as *mut *mut *mut dcomplex;
    unsafe extern "C" {
        pub(super) static mut g_exx: *mut EXX_t;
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
pub struct EXX_Struct {
    _private: [u8; 0],
}
