// Original source: source/exx_index.c.
// /*----------------------------------------------------------------------
//   exx_index.c
//
//   Indexing
//
//   Coded by M. Toyoda, 10/NOV/2009
// ----------------------------------------------------------------------*/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn abort() -> !;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn EXX_Vector_Distance(
        v: *const ::core::ffi::c_double,
        w: *const ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn EXX_Vector_F2C(
        v_c: *mut ::core::ffi::c_double,
        v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
    );
    fn EXX_Vector_F2C_Offsite(
        v_c: *mut ::core::ffi::c_double,
        v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
        icell: ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
    );
    fn EXX_Vector_PAO_Overlap(
        rc1: ::core::ffi::c_double,
        rc2: ::core::ffi::c_double,
        d: ::core::ffi::c_double,
        pair_rc: *mut ::core::ffi::c_double,
        pair_cx: *mut ::core::ffi::c_double,
    );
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
pub unsafe extern "C" fn EXX_Index_Cmp_Sites(
    mut iatom1: ::core::ffi::c_int,
    mut iatom2: ::core::ffi::c_int,
    mut icell: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ncd: ::core::ffi::c_int = 0;
    let mut ncell: ::core::ffi::c_int = 0;
    let mut ic0: ::core::ffi::c_int = 0;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    ncell = ncd * ncd * ncd;
    ic0 = (ncell - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    if icell > ic0 {
        'port_c_scope_8341: {
            return -(1 as ::core::ffi::c_int);
        }
    } else if icell == ic0 {
        'port_c_scope_8344: {
            if iatom1 < iatom2 {
                'port_c_scope_8347: {
                    return -(1 as ::core::ffi::c_int);
                }
            } else if iatom1 == iatom2 {
                'port_c_scope_8350: {
                    return 0 as ::core::ffi::c_int;
                }
            }
        }
    }
    return 1 as ::core::ffi::c_int;
}
#[no_mangle]
#[allow(unreachable_code)]
pub unsafe extern "C" fn EXX_Index_Cmp_OP(
    mut iatom1: ::core::ffi::c_int,
    mut iatom2: ::core::ffi::c_int,
    mut iatom3: ::core::ffi::c_int,
    mut iatom4: ::core::ffi::c_int,
    mut icell1: ::core::ffi::c_int,
    mut icell2: ::core::ffi::c_int,
    mut icell3: ::core::ffi::c_int,
    mut nshell_op: ::core::ffi::c_int,
    mut nshell_ep: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ncd_op: ::core::ffi::c_int = 0;
    let mut ncell_op: ::core::ffi::c_int = 0;
    let mut ic0_op: ::core::ffi::c_int = 0;
    let mut ncd_ep: ::core::ffi::c_int = 0;
    let mut ncell_ep: ::core::ffi::c_int = 0;
    let mut ic0_ep: ::core::ffi::c_int = 0;
    ncd_op = 2 as ::core::ffi::c_int * nshell_op + 1 as ::core::ffi::c_int;
    ncell_op = ncd_op * ncd_op * ncd_op;
    ic0_op = (ncell_op - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    ncd_ep = 2 as ::core::ffi::c_int * nshell_ep + 1 as ::core::ffi::c_int;
    ncell_ep = ncd_ep * ncd_ep * ncd_ep;
    ic0_ep = (ncell_ep - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    if ic0_ep > icell3 {
        'port_c_scope_8450: {
            return 1 as ::core::ffi::c_int;
        }
    } else if ic0_ep < icell3 {
        'port_c_scope_8453: {
            return -(1 as ::core::ffi::c_int);
        }
    } else {
        'port_c_scope_8454: {
            if iatom1 > iatom3 {
                'port_c_scope_8457: {
                    return 1 as ::core::ffi::c_int;
                }
            } else if iatom1 < iatom3 {
                'port_c_scope_8460: {
                    return -(1 as ::core::ffi::c_int);
                }
            } else {
                'port_c_scope_8461: {
                    if icell1 > icell2 {
                        'port_c_scope_8464: {
                            return 1 as ::core::ffi::c_int;
                        }
                    } else if icell1 < icell2 {
                        'port_c_scope_8467: {
                            return -(1 as ::core::ffi::c_int);
                        }
                    } else {
                        'port_c_scope_8468: {
                            if iatom2 > iatom4 {
                                'port_c_scope_8471: {
                                    return 1 as ::core::ffi::c_int;
                                }
                            } else if iatom2 < iatom4 {
                                'port_c_scope_8474: {
                                    return -(1 as ::core::ffi::c_int);
                                }
                            } else {
                                'port_c_scope_8475: {
                                    return 0 as ::core::ffi::c_int;
                                }
                            }
                        }
                    }
                }
            }
        }
    };
    fprintf(
        CGlobals::stderr,
        b"***ERROR: %s (%d)\n\0" as *const u8 as *const ::core::ffi::c_char,
        b"exx_index.c\0" as *const u8 as *const ::core::ffi::c_char,
        131 as ::core::ffi::c_int,
    );
    abort();
    return 0 as ::core::ffi::c_int;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_Cell2XYZ(
    mut icell: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
    mut c: *mut ::core::ffi::c_int,
) {
    let mut ncd: ::core::ffi::c_int = 0;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    *c.offset(0 as ::core::ffi::c_int as isize) = icell % ncd - nshell;
    *c.offset(1 as ::core::ffi::c_int as isize) = icell / ncd % ncd - nshell;
    *c.offset(2 as ::core::ffi::c_int as isize) = icell / ncd / ncd % ncd - nshell;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_XYZ2Cell(
    mut c: *mut ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut ncd: ::core::ffi::c_int = 0;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    if abs(*c.offset(0 as ::core::ffi::c_int as isize)) > nshell
        || abs(*c.offset(1 as ::core::ffi::c_int as isize)) > nshell
        || abs(*c.offset(2 as ::core::ffi::c_int as isize)) > nshell
    {
        'port_c_scope_8716: {
            return -(1 as ::core::ffi::c_int);
        }
    }
    return *c.offset(0 as ::core::ffi::c_int as isize)
        + nshell
        + (*c.offset(1 as ::core::ffi::c_int as isize) + nshell) * ncd
        + (*c.offset(2 as ::core::ffi::c_int as isize) + nshell) * ncd * ncd;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_Cell2Cartesian(
    mut icell: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
    mut pvec: *const ::core::ffi::c_double,
    mut c: *mut ::core::ffi::c_double,
) {
    let mut ncd: ::core::ffi::c_int = 0;
    let mut cf: [::core::ffi::c_double; 3] = [0.; 3];
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    cf[0 as ::core::ffi::c_int as usize] = (icell % ncd - nshell) as ::core::ffi::c_double;
    cf[1 as ::core::ffi::c_int as usize] = (icell / ncd % ncd - nshell) as ::core::ffi::c_double;
    cf[2 as ::core::ffi::c_int as usize] =
        (icell / ncd / ncd % ncd - nshell) as ::core::ffi::c_double;
    EXX_Vector_F2C(
        c,
        &raw mut cf as *mut ::core::ffi::c_double as *const ::core::ffi::c_double,
        pvec,
    );
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_OP_NShell(
    mut natom: ::core::ffi::c_int,
    mut atom_rc: *const ::core::ffi::c_double,
    mut atom_v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut nop: ::core::ffi::c_int = 0;
    let mut nop0: ::core::ffi::c_int = 0;
    nop0 = EXX_Index_OP(
        natom,
        0 as ::core::ffi::c_int,
        atom_rc,
        atom_v,
        pvec,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    'port_c_scope_8866: {
        i = 1 as ::core::ffi::c_int;
        while i < 100 as ::core::ffi::c_int {
            'port_c_scope_8873: {
                nop = EXX_Index_OP(
                    natom,
                    i,
                    atom_rc,
                    atom_v,
                    pvec,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                );
                if nop0 == nop {
                    'port_c_scope_8884: {
                        return i - 1 as ::core::ffi::c_int;
                    }
                }
                nop0 = nop;
            }
            i += 1;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_EP_NShell(
    mut natom: ::core::ffi::c_int,
    mut atom_rc: *const ::core::ffi::c_double,
    mut atom_v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
    mut rc_cut: ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut nep0: ::core::ffi::c_int = 0;
    nep0 = EXX_Index_EP(
        natom,
        0 as ::core::ffi::c_int,
        atom_rc,
        atom_v,
        pvec,
        rc_cut,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    'port_c_scope_9210: {
        i = 1 as ::core::ffi::c_int;
        while i < 100 as ::core::ffi::c_int {
            'port_c_scope_9217: {
                nep = EXX_Index_EP(
                    natom,
                    i,
                    atom_rc,
                    atom_v,
                    pvec,
                    rc_cut,
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                    ::core::ptr::null_mut::<::core::ffi::c_int>(),
                );
                if nep0 == nep {
                    'port_c_scope_9228: {
                        return i - 1 as ::core::ffi::c_int;
                    }
                }
                nep0 = nep;
            }
            i += 1;
        }
    }
    return -(1 as ::core::ffi::c_int);
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_OP(
    mut natom: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
    mut atom_rc: *const ::core::ffi::c_double,
    mut atom_v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
    mut op_atm1: *mut ::core::ffi::c_int,
    mut op_atm2: *mut ::core::ffi::c_int,
    mut op_cell: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut iatm1: ::core::ffi::c_int = 0;
    let mut iatm2: ::core::ffi::c_int = 0;
    let mut icell: ::core::ffi::c_int = 0;
    let mut ncell: ::core::ffi::c_int = 0;
    let mut ncd: ::core::ffi::c_int = 0;
    let mut nop: ::core::ffi::c_int = 0;
    let mut ic0: ::core::ffi::c_int = 0;
    let mut c1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut rc2: ::core::ffi::c_double = 0.;
    let mut cc: [::core::ffi::c_double; 3] = [0.; 3];
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    ncell = ncd * ncd * ncd;
    ic0 = (ncell - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    nop = 0 as ::core::ffi::c_int;
    'port_c_scope_8942: {
        iatm1 = 0 as ::core::ffi::c_int;
        while iatm1 < natom {
            'port_c_scope_8950: {
                EXX_Vector_F2C(
                    &raw mut c1 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * iatm1) as isize)
                        as *const ::core::ffi::c_double,
                    pvec as *const ::core::ffi::c_double,
                );
                rc1 = *atom_rc.offset(iatm1 as isize);
                'port_c_scope_8953: {
                    icell = ic0;
                    while icell < ncell {
                        'port_c_scope_8957: {
                            'port_c_scope_8958: {
                                iatm2 = 0 as ::core::ffi::c_int;
                                while iatm2 < natom {
                                    if !(icell == ic0 && iatm2 < iatm1) {
                                        EXX_Vector_F2C_Offsite(
                                            &raw mut c2 as *mut ::core::ffi::c_double,
                                            atom_v
                                                .offset((3 as ::core::ffi::c_int * iatm2) as isize)
                                                as *const ::core::ffi::c_double,
                                            pvec as *const ::core::ffi::c_double,
                                            icell,
                                            nshell,
                                        );
                                        rc2 = *atom_rc.offset(iatm2 as isize);
                                        d = EXX_Vector_Distance(
                                            &raw mut c1 as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_double,
                                            &raw mut c2 as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_double,
                                        );
                                        if !(d > rc1 + rc2) {
                                            if !op_atm1.is_null() {
                                                'port_c_scope_9001: {
                                                    *op_atm1.offset(nop as isize) = iatm1;
                                                }
                                            }
                                            if !op_atm2.is_null() {
                                                'port_c_scope_8988: {
                                                    *op_atm2.offset(nop as isize) = iatm2;
                                                }
                                            }
                                            if !op_cell.is_null() {
                                                'port_c_scope_8975: {
                                                    *op_cell.offset(nop as isize) = icell;
                                                }
                                            }
                                            nop += 1;
                                        }
                                    }
                                    iatm2 += 1;
                                }
                            }
                        }
                        icell += 1;
                    }
                }
            }
            iatm1 += 1;
        }
    }
    return nop;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_EQ(
    mut natom: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
    mut atom_rc: *const ::core::ffi::c_double,
    mut atom_v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
    mut rc_cut: ::core::ffi::c_double,
    mut eq_atom1: *mut ::core::ffi::c_int,
    mut eq_atom2: *mut ::core::ffi::c_int,
    mut eq_atom3: *mut ::core::ffi::c_int,
    mut eq_atom4: *mut ::core::ffi::c_int,
    mut eq_cell1: *mut ::core::ffi::c_int,
    mut eq_cell2: *mut ::core::ffi::c_int,
    mut eq_cell3: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut iatm1: ::core::ffi::c_int = 0;
    let mut iatm2: ::core::ffi::c_int = 0;
    let mut iatm3: ::core::ffi::c_int = 0;
    let mut iatm4: ::core::ffi::c_int = 0;
    let mut icell1: ::core::ffi::c_int = 0;
    let mut icell2: ::core::ffi::c_int = 0;
    let mut icell3: ::core::ffi::c_int = 0;
    let mut neq: ::core::ffi::c_int = 0;
    let mut ncell: ::core::ffi::c_int = 0;
    let mut ncd: ::core::ffi::c_int = 0;
    let mut nshell_op: ::core::ffi::c_int = 0;
    let mut ncell_op: ::core::ffi::c_int = 0;
    let mut ncd_op: ::core::ffi::c_int = 0;
    let mut ic0_op: ::core::ffi::c_int = 0;
    let mut iscr: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut rc2: ::core::ffi::c_double = 0.;
    let mut rc3: ::core::ffi::c_double = 0.;
    let mut rc4: ::core::ffi::c_double = 0.;
    let mut rc12: ::core::ffi::c_double = 0.;
    let mut rc34: ::core::ffi::c_double = 0.;
    let mut cx12: ::core::ffi::c_double = 0.;
    let mut cx34: ::core::ffi::c_double = 0.;
    let mut c1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c4: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c12: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34_off: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut d12: ::core::ffi::c_double = 0.;
    let mut d34: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    nshell_op = EXX_Index_OP_NShell(natom, atom_rc, atom_v, pvec);
    ncd_op = 2 as ::core::ffi::c_int * nshell_op + 1 as ::core::ffi::c_int;
    ncell_op = ncd_op * ncd_op * ncd_op;
    ic0_op = (ncell_op - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    ncell = ncd * ncd * ncd;
    neq = 0 as ::core::ffi::c_int;
    iscr = (rc_cut > 1e-10f64) as ::core::ffi::c_int;
    'port_c_scope_10204: {
        iatm1 = 0 as ::core::ffi::c_int;
        while iatm1 < natom {
            'port_c_scope_10212: {
                EXX_Vector_F2C(
                    &raw mut c1 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * iatm1) as isize)
                        as *const ::core::ffi::c_double,
                    pvec as *const ::core::ffi::c_double,
                );
                rc1 = *atom_rc.offset(iatm1 as isize);
                'port_c_scope_10215: {
                    icell1 = 0 as ::core::ffi::c_int;
                    while icell1 < ncell_op {
                        'port_c_scope_10219: {
                            'port_c_scope_10220: {
                                iatm2 = 0 as ::core::ffi::c_int;
                                while iatm2 < natom {
                                    EXX_Vector_F2C_Offsite(
                                        &raw mut c2 as *mut ::core::ffi::c_double,
                                        atom_v.offset((3 as ::core::ffi::c_int * iatm2) as isize)
                                            as *const ::core::ffi::c_double,
                                        pvec as *const ::core::ffi::c_double,
                                        icell1,
                                        nshell_op,
                                    );
                                    rc2 = *atom_rc.offset(iatm2 as isize);
                                    d12 = EXX_Vector_Distance(
                                        &raw mut c1 as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_double,
                                        &raw mut c2 as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_double,
                                    );
                                    if !(d12 > rc1 + rc2) {
                                        EXX_Vector_PAO_Overlap(
                                            rc1,
                                            rc2,
                                            d12,
                                            &raw mut rc12,
                                            &raw mut cx12,
                                        );
                                        c12[0 as ::core::ffi::c_int as usize] = cx12
                                            * c1[0 as ::core::ffi::c_int as usize]
                                            + (1.0f64 - cx12)
                                                * c2[0 as ::core::ffi::c_int as usize];
                                        c12[1 as ::core::ffi::c_int as usize] = cx12
                                            * c1[1 as ::core::ffi::c_int as usize]
                                            + (1.0f64 - cx12)
                                                * c2[1 as ::core::ffi::c_int as usize];
                                        c12[2 as ::core::ffi::c_int as usize] = cx12
                                            * c1[2 as ::core::ffi::c_int as usize]
                                            + (1.0f64 - cx12)
                                                * c2[2 as ::core::ffi::c_int as usize];
                                        'port_c_scope_10233: {
                                            iatm3 = 0 as ::core::ffi::c_int;
                                            while iatm3 < natom {
                                                'port_c_scope_10237: {
                                                    EXX_Vector_F2C(
                                                        &raw mut c3 as *mut ::core::ffi::c_double,
                                                        atom_v.offset(
                                                            (3 as ::core::ffi::c_int * iatm3)
                                                                as isize,
                                                        )
                                                            as *const ::core::ffi::c_double,
                                                        pvec as *const ::core::ffi::c_double,
                                                    );
                                                    rc3 = *atom_rc.offset(iatm3 as isize);
                                                    'port_c_scope_10240: {
                                                        icell2 = 0 as ::core::ffi::c_int;
                                                        while icell2 < ncell_op {
                                                            'port_c_scope_10244: {
                                                                'port_c_scope_10245: {
                                                                    iatm4 = 0 as ::core::ffi::c_int;
                                                                    while iatm4 < natom {
                                                                        EXX_Vector_F2C_Offsite(
                                                                            &raw mut c4 as *mut ::core::ffi::c_double,
                                                                            atom_v.offset((3 as ::core::ffi::c_int * iatm4) as isize)
                                                                                as *const ::core::ffi::c_double,
                                                                            pvec as *const ::core::ffi::c_double,
                                                                            icell2,
                                                                            nshell_op,
                                                                        );
                                                                        rc4 = *atom_rc
                                                                            .offset(iatm4 as isize);
                                                                        d34 = EXX_Vector_Distance(
                                                                            &raw mut c3 as *mut ::core::ffi::c_double
                                                                                as *const ::core::ffi::c_double,
                                                                            &raw mut c4 as *mut ::core::ffi::c_double
                                                                                as *const ::core::ffi::c_double,
                                                                        );
                                                                        if !(d34 > rc3 + rc4) {
                                                                            EXX_Vector_PAO_Overlap(
                                                                                rc3,
                                                                                rc4,
                                                                                d34,
                                                                                &raw mut rc34,
                                                                                &raw mut cx34,
                                                                            );
                                                                            c34[0 as ::core::ffi::c_int as usize] = cx34
                                                                                * c3[0 as ::core::ffi::c_int as usize]
                                                                                + (1.0f64 - cx34) * c4[0 as ::core::ffi::c_int as usize];
                                                                            c34[1 as ::core::ffi::c_int as usize] = cx34
                                                                                * c3[1 as ::core::ffi::c_int as usize]
                                                                                + (1.0f64 - cx34) * c4[1 as ::core::ffi::c_int as usize];
                                                                            c34[2 as ::core::ffi::c_int as usize] = cx34
                                                                                * c3[2 as ::core::ffi::c_int as usize]
                                                                                + (1.0f64 - cx34) * c4[2 as ::core::ffi::c_int as usize];
                                                                            'port_c_scope_10258: {
                                                                                let mut current_block_64: u64;
                                                                                icell3 = 0 as ::core::ffi::c_int;
                                                                                while icell3 < ncell
                                                                                {
                                                                                    x = (icell3 % ncd - nshell) as ::core::ffi::c_double;
                                                                                    y = (icell3 / ncd % ncd - nshell) as ::core::ffi::c_double;
                                                                                    z = (icell3 / ncd / ncd % ncd - nshell)
                                                                                        as ::core::ffi::c_double;
                                                                                    cc3[0 as ::core::ffi::c_int as usize] = *pvec
                                                                                        .offset(0 as ::core::ffi::c_int as isize) * x
                                                                                        + *pvec.offset(3 as ::core::ffi::c_int as isize) * y
                                                                                        + *pvec.offset(6 as ::core::ffi::c_int as isize) * z;
                                                                                    cc3[1 as ::core::ffi::c_int as usize] = *pvec
                                                                                        .offset(1 as ::core::ffi::c_int as isize) * x
                                                                                        + *pvec.offset(4 as ::core::ffi::c_int as isize) * y
                                                                                        + *pvec.offset(7 as ::core::ffi::c_int as isize) * z;
                                                                                    cc3[2 as ::core::ffi::c_int as usize] = *pvec
                                                                                        .offset(2 as ::core::ffi::c_int as isize) * x
                                                                                        + *pvec.offset(5 as ::core::ffi::c_int as isize) * y
                                                                                        + *pvec.offset(8 as ::core::ffi::c_int as isize) * z;
                                                                                    c34_off[0 as ::core::ffi::c_int as usize] = c34[0
                                                                                        as ::core::ffi::c_int as usize]
                                                                                        + cc3[0 as ::core::ffi::c_int as usize];
                                                                                    c34_off[1 as ::core::ffi::c_int as usize] = c34[1
                                                                                        as ::core::ffi::c_int as usize]
                                                                                        + cc3[1 as ::core::ffi::c_int as usize];
                                                                                    c34_off[2 as ::core::ffi::c_int as usize] = c34[2
                                                                                        as ::core::ffi::c_int as usize]
                                                                                        + cc3[2 as ::core::ffi::c_int as usize];
                                                                                    if iscr != 0 {
                                                                                        d = EXX_Vector_Distance(
                                                                                            &raw mut c12 as *mut ::core::ffi::c_double
                                                                                                as *const ::core::ffi::c_double,
                                                                                            &raw mut c34_off as *mut ::core::ffi::c_double
                                                                                                as *const ::core::ffi::c_double,
                                                                                        );
                                                                                        if d > rc_cut + rc12 + rc34 {
                                                                                            current_block_64 = 18377268871191777778;
                                                                                        } else {
                                                                                            current_block_64 = 3222590281903869779;
                                                                                        }
                                                                                    } else {
                                                                                        current_block_64 = 3222590281903869779;
                                                                                    }
                                                                                    match current_block_64 {
                                                                                        3222590281903869779 => {
                                                                                            if !eq_atom1.is_null() {
                                                                                                'port_c_scope_10362: {
                                                                                                    *eq_atom1.offset(neq as isize) = iatm1;
                                                                                                }
                                                                                            }
                                                                                            if !eq_atom2.is_null() {
                                                                                                'port_c_scope_10349: {
                                                                                                    *eq_atom2.offset(neq as isize) = iatm2;
                                                                                                }
                                                                                            }
                                                                                            if !eq_atom3.is_null() {
                                                                                                'port_c_scope_10336: {
                                                                                                    *eq_atom3.offset(neq as isize) = iatm3;
                                                                                                }
                                                                                            }
                                                                                            if !eq_atom4.is_null() {
                                                                                                'port_c_scope_10323: {
                                                                                                    *eq_atom4.offset(neq as isize) = iatm4;
                                                                                                }
                                                                                            }
                                                                                            if !eq_cell1.is_null() {
                                                                                                'port_c_scope_10310: {
                                                                                                    *eq_cell1.offset(neq as isize) = icell1;
                                                                                                }
                                                                                            }
                                                                                            if !eq_cell2.is_null() {
                                                                                                'port_c_scope_10297: {
                                                                                                    *eq_cell2.offset(neq as isize) = icell2;
                                                                                                }
                                                                                            }
                                                                                            if !eq_cell3.is_null() {
                                                                                                'port_c_scope_10284: {
                                                                                                    *eq_cell3.offset(neq as isize) = icell3;
                                                                                                }
                                                                                            }
                                                                                            neq += 1;
                                                                                        }
                                                                                        _ => {}
                                                                                    }
                                                                                    icell3 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        iatm4 += 1;
                                                                    }
                                                                }
                                                            }
                                                            icell2 += 1;
                                                        }
                                                    }
                                                }
                                                iatm3 += 1;
                                            }
                                        }
                                    }
                                    iatm2 += 1;
                                }
                            }
                        }
                        icell1 += 1;
                    }
                }
            }
            iatm1 += 1;
        }
    }
    return neq;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_EP(
    mut natom: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
    mut atom_rc: *const ::core::ffi::c_double,
    mut atom_v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
    mut rc_cut: ::core::ffi::c_double,
    mut ep_atom1: *mut ::core::ffi::c_int,
    mut ep_atom2: *mut ::core::ffi::c_int,
    mut ep_cell: *mut ::core::ffi::c_int,
) -> ::core::ffi::c_int {
    let mut iatm1: ::core::ffi::c_int = 0;
    let mut iatm2: ::core::ffi::c_int = 0;
    let mut iatm3: ::core::ffi::c_int = 0;
    let mut iatm4: ::core::ffi::c_int = 0;
    let mut icell1: ::core::ffi::c_int = 0;
    let mut icell2: ::core::ffi::c_int = 0;
    let mut icell3: ::core::ffi::c_int = 0;
    let mut nshell_op: ::core::ffi::c_int = 0;
    let mut ncd_op: ::core::ffi::c_int = 0;
    let mut ncell_op: ::core::ffi::c_int = 0;
    let mut ic0_op: ::core::ffi::c_int = 0;
    let mut ncd: ::core::ffi::c_int = 0;
    let mut ncell: ::core::ffi::c_int = 0;
    let mut iflag: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut iscr: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut c1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c4: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c12: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34: [::core::ffi::c_double; 3] = [0.; 3];
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut rc2: ::core::ffi::c_double = 0.;
    let mut rc3: ::core::ffi::c_double = 0.;
    let mut rc4: ::core::ffi::c_double = 0.;
    let mut d12: ::core::ffi::c_double = 0.;
    let mut d34: ::core::ffi::c_double = 0.;
    let mut rc12: ::core::ffi::c_double = 0.;
    let mut rc34: ::core::ffi::c_double = 0.;
    let mut cx12: ::core::ffi::c_double = 0.;
    let mut cx34: ::core::ffi::c_double = 0.;
    let mut c34_off: [::core::ffi::c_double; 3] = [0.; 3];
    let mut d: ::core::ffi::c_double = 0.;
    nshell_op = EXX_Index_OP_NShell(natom, atom_rc, atom_v, pvec);
    ncd_op = 2 as ::core::ffi::c_int * nshell_op + 1 as ::core::ffi::c_int;
    ncell_op = ncd_op * ncd_op * ncd_op;
    ic0_op = (ncell_op - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    ncell = ncd * ncd * ncd;
    nep = 0 as ::core::ffi::c_int;
    iscr = (rc_cut > 1e-10f64) as ::core::ffi::c_int;
    'port_c_scope_9296: {
        iatm1 = 0 as ::core::ffi::c_int;
        while iatm1 < natom {
            'port_c_scope_9304: {
                EXX_Vector_F2C(
                    &raw mut c1 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * iatm1) as isize)
                        as *const ::core::ffi::c_double,
                    pvec as *const ::core::ffi::c_double,
                );
                rc1 = *atom_rc.offset(iatm1 as isize);
                'port_c_scope_9307: {
                    iatm3 = 0 as ::core::ffi::c_int;
                    while iatm3 < natom {
                        'port_c_scope_9311: {
                            EXX_Vector_F2C(
                                &raw mut c3 as *mut ::core::ffi::c_double,
                                atom_v.offset((3 as ::core::ffi::c_int * iatm3) as isize)
                                    as *const ::core::ffi::c_double,
                                pvec as *const ::core::ffi::c_double,
                            );
                            rc3 = *atom_rc.offset(iatm3 as isize);
                            'port_c_scope_9314: {
                                icell3 = 0 as ::core::ffi::c_int;
                                while icell3 < ncell {
                                    'port_c_scope_9318: {
                                        x = (icell3 % ncd - nshell) as ::core::ffi::c_double;
                                        y = (icell3 / ncd % ncd - nshell) as ::core::ffi::c_double;
                                        z = (icell3 / ncd / ncd % ncd - nshell)
                                            as ::core::ffi::c_double;
                                        cc3[0 as ::core::ffi::c_int as usize] = *pvec
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            * x
                                            + *pvec.offset(3 as ::core::ffi::c_int as isize) * y
                                            + *pvec.offset(6 as ::core::ffi::c_int as isize) * z;
                                        cc3[1 as ::core::ffi::c_int as usize] = *pvec
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            * x
                                            + *pvec.offset(4 as ::core::ffi::c_int as isize) * y
                                            + *pvec.offset(7 as ::core::ffi::c_int as isize) * z;
                                        cc3[2 as ::core::ffi::c_int as usize] = *pvec
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            * x
                                            + *pvec.offset(5 as ::core::ffi::c_int as isize) * y
                                            + *pvec.offset(8 as ::core::ffi::c_int as isize) * z;
                                        iflag = 0 as ::core::ffi::c_int;
                                        'port_c_scope_9326: {
                                            icell1 = 0 as ::core::ffi::c_int;
                                            while icell1 < ncell_op
                                                && 0 as ::core::ffi::c_int == iflag
                                            {
                                                'port_c_scope_9380: {
                                                    'port_c_scope_9381: {
                                                        iatm2 = 0 as ::core::ffi::c_int;
                                                        while iatm2 < natom
                                                            && 0 as ::core::ffi::c_int == iflag
                                                        {
                                                            EXX_Vector_F2C_Offsite(
                                                                &raw mut c2
                                                                    as *mut ::core::ffi::c_double,
                                                                atom_v.offset(
                                                                    (3 as ::core::ffi::c_int
                                                                        * iatm2)
                                                                        as isize,
                                                                )
                                                                    as *const ::core::ffi::c_double,
                                                                pvec
                                                                    as *const ::core::ffi::c_double,
                                                                icell1,
                                                                nshell_op,
                                                            );
                                                            rc2 = *atom_rc.offset(iatm2 as isize);
                                                            d12 = EXX_Vector_Distance(
                                                                &raw mut c1
                                                                    as *mut ::core::ffi::c_double
                                                                    as *const ::core::ffi::c_double,
                                                                &raw mut c2
                                                                    as *mut ::core::ffi::c_double
                                                                    as *const ::core::ffi::c_double,
                                                            );
                                                            if !(d12 > rc1 + rc2) {
                                                                EXX_Vector_PAO_Overlap(
                                                                    rc1,
                                                                    rc2,
                                                                    d12,
                                                                    &raw mut rc12,
                                                                    &raw mut cx12,
                                                                );
                                                                c12[0 as ::core::ffi::c_int
                                                                    as usize] = cx12
                                                                    * c1[0 as ::core::ffi::c_int
                                                                        as usize]
                                                                    + (1.0f64 - cx12)
                                                                        * c2[0 as ::core::ffi::c_int
                                                                            as usize];
                                                                c12[1 as ::core::ffi::c_int
                                                                    as usize] = cx12
                                                                    * c1[1 as ::core::ffi::c_int
                                                                        as usize]
                                                                    + (1.0f64 - cx12)
                                                                        * c2[1 as ::core::ffi::c_int
                                                                            as usize];
                                                                c12[2 as ::core::ffi::c_int
                                                                    as usize] = cx12
                                                                    * c1[2 as ::core::ffi::c_int
                                                                        as usize]
                                                                    + (1.0f64 - cx12)
                                                                        * c2[2 as ::core::ffi::c_int
                                                                            as usize];
                                                                'port_c_scope_9394: {
                                                                    icell2 =
                                                                        0 as ::core::ffi::c_int;
                                                                    while icell2 < ncell_op
                                                                        && 0 as ::core::ffi::c_int
                                                                            == iflag
                                                                    {
                                                                        'port_c_scope_9398: {
                                                                            'port_c_scope_9399: {
                                                                                let mut current_block_44: u64;
                                                                                iatm4 = 0 as ::core::ffi::c_int;
                                                                                while iatm4 < natom && 0 as ::core::ffi::c_int == iflag {
                                                                                    EXX_Vector_F2C_Offsite(
                                                                                        &raw mut c4 as *mut ::core::ffi::c_double,
                                                                                        atom_v.offset((3 as ::core::ffi::c_int * iatm4) as isize)
                                                                                            as *const ::core::ffi::c_double,
                                                                                        pvec as *const ::core::ffi::c_double,
                                                                                        icell2,
                                                                                        nshell_op,
                                                                                    );
                                                                                    rc4 = *atom_rc.offset(iatm4 as isize);
                                                                                    d34 = EXX_Vector_Distance(
                                                                                        &raw mut c3 as *mut ::core::ffi::c_double
                                                                                            as *const ::core::ffi::c_double,
                                                                                        &raw mut c4 as *mut ::core::ffi::c_double
                                                                                            as *const ::core::ffi::c_double,
                                                                                    );
                                                                                    if !(d34 > rc3 + rc4) {
                                                                                        if iscr != 0 {
                                                                                            EXX_Vector_PAO_Overlap(
                                                                                                rc3,
                                                                                                rc4,
                                                                                                d34,
                                                                                                &raw mut rc34,
                                                                                                &raw mut cx34,
                                                                                            );
                                                                                            c34[0 as ::core::ffi::c_int as usize] = cx34
                                                                                                * c3[0 as ::core::ffi::c_int as usize]
                                                                                                + (1.0f64 - cx34) * c4[0 as ::core::ffi::c_int as usize];
                                                                                            c34[1 as ::core::ffi::c_int as usize] = cx34
                                                                                                * c3[1 as ::core::ffi::c_int as usize]
                                                                                                + (1.0f64 - cx34) * c4[1 as ::core::ffi::c_int as usize];
                                                                                            c34[2 as ::core::ffi::c_int as usize] = cx34
                                                                                                * c3[2 as ::core::ffi::c_int as usize]
                                                                                                + (1.0f64 - cx34) * c4[2 as ::core::ffi::c_int as usize];
                                                                                            c34_off[0 as ::core::ffi::c_int as usize] = c34[0
                                                                                                as ::core::ffi::c_int as usize]
                                                                                                + cc3[0 as ::core::ffi::c_int as usize];
                                                                                            c34_off[1 as ::core::ffi::c_int as usize] = c34[1
                                                                                                as ::core::ffi::c_int as usize]
                                                                                                + cc3[1 as ::core::ffi::c_int as usize];
                                                                                            c34_off[2 as ::core::ffi::c_int as usize] = c34[2
                                                                                                as ::core::ffi::c_int as usize]
                                                                                                + cc3[2 as ::core::ffi::c_int as usize];
                                                                                            d = EXX_Vector_Distance(
                                                                                                &raw mut c12 as *mut ::core::ffi::c_double
                                                                                                    as *const ::core::ffi::c_double,
                                                                                                &raw mut c34_off as *mut ::core::ffi::c_double
                                                                                                    as *const ::core::ffi::c_double,
                                                                                            );
                                                                                            if d > rc_cut + rc12 + rc34 {
                                                                                                current_block_44 = 11459959175219260272;
                                                                                            } else {
                                                                                                current_block_44 = 15512526488502093901;
                                                                                            }
                                                                                        } else {
                                                                                            current_block_44 = 15512526488502093901;
                                                                                        }
                                                                                        match current_block_44 {
                                                                                            11459959175219260272 => {}
                                                                                            _ => {
                                                                                                iflag = 1 as ::core::ffi::c_int;
                                                                                            }
                                                                                        }
                                                                                    }
                                                                                    iatm4 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        icell2 += 1;
                                                                    }
                                                                }
                                                            }
                                                            iatm2 += 1;
                                                        }
                                                    }
                                                }
                                                icell1 += 1;
                                            }
                                        }
                                        if iflag != 0 {
                                            'port_c_scope_9329: {
                                                if !ep_atom1.is_null() {
                                                    'port_c_scope_9363: {
                                                        *ep_atom1.offset(nep as isize) = iatm1;
                                                    }
                                                }
                                                if !ep_atom2.is_null() {
                                                    'port_c_scope_9350: {
                                                        *ep_atom2.offset(nep as isize) = iatm3;
                                                    }
                                                }
                                                if !ep_cell.is_null() {
                                                    'port_c_scope_9337: {
                                                        *ep_cell.offset(nep as isize) = icell3;
                                                    }
                                                }
                                                nep += 1;
                                            }
                                        }
                                    }
                                    icell3 += 1;
                                }
                            }
                        }
                        iatm3 += 1;
                    }
                }
            }
            iatm1 += 1;
        }
    }
    return nep;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_NQ_Full(
    mut natom: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
    mut atom_rc: *const ::core::ffi::c_double,
    mut atom_v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
    mut rc_cut: ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut iatm1: ::core::ffi::c_int = 0;
    let mut iatm2: ::core::ffi::c_int = 0;
    let mut iatm3: ::core::ffi::c_int = 0;
    let mut iatm4: ::core::ffi::c_int = 0;
    let mut icell1: ::core::ffi::c_int = 0;
    let mut icell2: ::core::ffi::c_int = 0;
    let mut icell3: ::core::ffi::c_int = 0;
    let mut ic0: ::core::ffi::c_int = 0;
    let mut nq: ::core::ffi::c_int = 0;
    let mut ncell: ::core::ffi::c_int = 0;
    let mut ncd: ::core::ffi::c_int = 0;
    let mut nshell_op: ::core::ffi::c_int = 0;
    let mut ncell_op: ::core::ffi::c_int = 0;
    let mut ncd_op: ::core::ffi::c_int = 0;
    let mut ic0_op: ::core::ffi::c_int = 0;
    let mut iscr: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut rc2: ::core::ffi::c_double = 0.;
    let mut rc3: ::core::ffi::c_double = 0.;
    let mut rc4: ::core::ffi::c_double = 0.;
    let mut rc12: ::core::ffi::c_double = 0.;
    let mut rc34: ::core::ffi::c_double = 0.;
    let mut cx12: ::core::ffi::c_double = 0.;
    let mut cx34: ::core::ffi::c_double = 0.;
    let mut c1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c4: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c12: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34_off: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut d12: ::core::ffi::c_double = 0.;
    let mut d34: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    nshell_op = EXX_Index_OP_NShell(natom, atom_rc, atom_v, pvec);
    ncd_op = 2 as ::core::ffi::c_int * nshell_op + 1 as ::core::ffi::c_int;
    ncell_op = ncd_op * ncd_op * ncd_op;
    ic0_op = (ncell_op - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    ncell = ncd * ncd * ncd;
    ic0 = (ncell - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    nq = 0 as ::core::ffi::c_int;
    iscr = (rc_cut > 1e-10f64) as ::core::ffi::c_int;
    'port_c_scope_11090: {
        iatm1 = 0 as ::core::ffi::c_int;
        while iatm1 < natom {
            'port_c_scope_11098: {
                EXX_Vector_F2C(
                    &raw mut c1 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * iatm1) as isize)
                        as *const ::core::ffi::c_double,
                    pvec as *const ::core::ffi::c_double,
                );
                rc1 = *atom_rc.offset(iatm1 as isize);
                'port_c_scope_11101: {
                    icell1 = 0 as ::core::ffi::c_int;
                    while icell1 < ncell_op {
                        'port_c_scope_11105: {
                            'port_c_scope_11106: {
                                iatm2 = 0 as ::core::ffi::c_int;
                                while iatm2 < natom {
                                    EXX_Vector_F2C_Offsite(
                                        &raw mut c2 as *mut ::core::ffi::c_double,
                                        atom_v.offset((3 as ::core::ffi::c_int * iatm2) as isize)
                                            as *const ::core::ffi::c_double,
                                        pvec as *const ::core::ffi::c_double,
                                        icell1,
                                        nshell_op,
                                    );
                                    rc2 = *atom_rc.offset(iatm2 as isize);
                                    d12 = EXX_Vector_Distance(
                                        &raw mut c1 as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_double,
                                        &raw mut c2 as *mut ::core::ffi::c_double
                                            as *const ::core::ffi::c_double,
                                    );
                                    if !(d12 > rc1 + rc2) {
                                        EXX_Vector_PAO_Overlap(
                                            rc1,
                                            rc2,
                                            d12,
                                            &raw mut rc12,
                                            &raw mut cx12,
                                        );
                                        c12[0 as ::core::ffi::c_int as usize] = cx12
                                            * c1[0 as ::core::ffi::c_int as usize]
                                            + (1.0f64 - cx12)
                                                * c2[0 as ::core::ffi::c_int as usize];
                                        c12[1 as ::core::ffi::c_int as usize] = cx12
                                            * c1[1 as ::core::ffi::c_int as usize]
                                            + (1.0f64 - cx12)
                                                * c2[1 as ::core::ffi::c_int as usize];
                                        c12[2 as ::core::ffi::c_int as usize] = cx12
                                            * c1[2 as ::core::ffi::c_int as usize]
                                            + (1.0f64 - cx12)
                                                * c2[2 as ::core::ffi::c_int as usize];
                                        'port_c_scope_11119: {
                                            iatm3 = 0 as ::core::ffi::c_int;
                                            while iatm3 < natom {
                                                'port_c_scope_11123: {
                                                    EXX_Vector_F2C(
                                                        &raw mut c3 as *mut ::core::ffi::c_double,
                                                        atom_v.offset(
                                                            (3 as ::core::ffi::c_int * iatm3)
                                                                as isize,
                                                        )
                                                            as *const ::core::ffi::c_double,
                                                        pvec as *const ::core::ffi::c_double,
                                                    );
                                                    rc3 = *atom_rc.offset(iatm3 as isize);
                                                    'port_c_scope_11126: {
                                                        icell2 = 0 as ::core::ffi::c_int;
                                                        while icell2 < ncell_op {
                                                            'port_c_scope_11130: {
                                                                'port_c_scope_11131: {
                                                                    iatm4 = 0 as ::core::ffi::c_int;
                                                                    while iatm4 < natom {
                                                                        EXX_Vector_F2C_Offsite(
                                                                            &raw mut c4 as *mut ::core::ffi::c_double,
                                                                            atom_v.offset((3 as ::core::ffi::c_int * iatm4) as isize)
                                                                                as *const ::core::ffi::c_double,
                                                                            pvec as *const ::core::ffi::c_double,
                                                                            icell2,
                                                                            nshell_op,
                                                                        );
                                                                        rc4 = *atom_rc
                                                                            .offset(iatm4 as isize);
                                                                        d34 = EXX_Vector_Distance(
                                                                            &raw mut c3 as *mut ::core::ffi::c_double
                                                                                as *const ::core::ffi::c_double,
                                                                            &raw mut c4 as *mut ::core::ffi::c_double
                                                                                as *const ::core::ffi::c_double,
                                                                        );
                                                                        if !(d34 > rc3 + rc4) {
                                                                            EXX_Vector_PAO_Overlap(
                                                                                rc3,
                                                                                rc4,
                                                                                d34,
                                                                                &raw mut rc34,
                                                                                &raw mut cx34,
                                                                            );
                                                                            c34[0 as ::core::ffi::c_int as usize] = cx34
                                                                                * c3[0 as ::core::ffi::c_int as usize]
                                                                                + (1.0f64 - cx34) * c4[0 as ::core::ffi::c_int as usize];
                                                                            c34[1 as ::core::ffi::c_int as usize] = cx34
                                                                                * c3[1 as ::core::ffi::c_int as usize]
                                                                                + (1.0f64 - cx34) * c4[1 as ::core::ffi::c_int as usize];
                                                                            c34[2 as ::core::ffi::c_int as usize] = cx34
                                                                                * c3[2 as ::core::ffi::c_int as usize]
                                                                                + (1.0f64 - cx34) * c4[2 as ::core::ffi::c_int as usize];
                                                                            'port_c_scope_11144: {
                                                                                let mut current_block_44: u64;
                                                                                icell3 = 0 as ::core::ffi::c_int;
                                                                                while icell3 < ncell
                                                                                {
                                                                                    if iscr != 0 {
                                                                                        x = (icell3 % ncd - nshell) as ::core::ffi::c_double;
                                                                                        y = (icell3 / ncd % ncd - nshell) as ::core::ffi::c_double;
                                                                                        z = (icell3 / ncd / ncd % ncd - nshell)
                                                                                            as ::core::ffi::c_double;
                                                                                        cc3[0 as ::core::ffi::c_int as usize] = *pvec
                                                                                            .offset(0 as ::core::ffi::c_int as isize) * x
                                                                                            + *pvec.offset(3 as ::core::ffi::c_int as isize) * y
                                                                                            + *pvec.offset(6 as ::core::ffi::c_int as isize) * z;
                                                                                        cc3[1 as ::core::ffi::c_int as usize] = *pvec
                                                                                            .offset(1 as ::core::ffi::c_int as isize) * x
                                                                                            + *pvec.offset(4 as ::core::ffi::c_int as isize) * y
                                                                                            + *pvec.offset(7 as ::core::ffi::c_int as isize) * z;
                                                                                        cc3[2 as ::core::ffi::c_int as usize] = *pvec
                                                                                            .offset(2 as ::core::ffi::c_int as isize) * x
                                                                                            + *pvec.offset(5 as ::core::ffi::c_int as isize) * y
                                                                                            + *pvec.offset(8 as ::core::ffi::c_int as isize) * z;
                                                                                        c34_off[0 as ::core::ffi::c_int as usize] = c34[0
                                                                                            as ::core::ffi::c_int as usize]
                                                                                            + cc3[0 as ::core::ffi::c_int as usize];
                                                                                        c34_off[1 as ::core::ffi::c_int as usize] = c34[1
                                                                                            as ::core::ffi::c_int as usize]
                                                                                            + cc3[1 as ::core::ffi::c_int as usize];
                                                                                        c34_off[2 as ::core::ffi::c_int as usize] = c34[2
                                                                                            as ::core::ffi::c_int as usize]
                                                                                            + cc3[2 as ::core::ffi::c_int as usize];
                                                                                        d = EXX_Vector_Distance(
                                                                                            &raw mut c12 as *mut ::core::ffi::c_double
                                                                                                as *const ::core::ffi::c_double,
                                                                                            &raw mut c34_off as *mut ::core::ffi::c_double
                                                                                                as *const ::core::ffi::c_double,
                                                                                        );
                                                                                        if d > rc_cut + rc12 + rc34 {
                                                                                            current_block_44 = 17500079516916021833;
                                                                                        } else {
                                                                                            current_block_44 = 2480299350034459858;
                                                                                        }
                                                                                    } else {
                                                                                        current_block_44 = 2480299350034459858;
                                                                                    }
                                                                                    match current_block_44 {
                                                                                        2480299350034459858 => {
                                                                                            nq += 1;
                                                                                        }
                                                                                        _ => {}
                                                                                    }
                                                                                    icell3 += 1;
                                                                                }
                                                                            }
                                                                        }
                                                                        iatm4 += 1;
                                                                    }
                                                                }
                                                            }
                                                            icell2 += 1;
                                                        }
                                                    }
                                                }
                                                iatm3 += 1;
                                            }
                                        }
                                    }
                                    iatm2 += 1;
                                }
                            }
                        }
                        icell1 += 1;
                    }
                }
            }
            iatm1 += 1;
        }
    }
    return nq;
}
#[no_mangle]
pub unsafe extern "C" fn EXX_Index_NQ_Reduced(
    mut natom: ::core::ffi::c_int,
    mut nshell: ::core::ffi::c_int,
    mut atom_rc: *const ::core::ffi::c_double,
    mut atom_v: *const ::core::ffi::c_double,
    mut pvec: *const ::core::ffi::c_double,
    mut rc_cut: ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut iatm1: ::core::ffi::c_int = 0;
    let mut iatm2: ::core::ffi::c_int = 0;
    let mut iatm3: ::core::ffi::c_int = 0;
    let mut iatm4: ::core::ffi::c_int = 0;
    let mut icell1: ::core::ffi::c_int = 0;
    let mut icell2: ::core::ffi::c_int = 0;
    let mut icell3: ::core::ffi::c_int = 0;
    let mut ic0: ::core::ffi::c_int = 0;
    let mut nq: ::core::ffi::c_int = 0;
    let mut ncell: ::core::ffi::c_int = 0;
    let mut ncd: ::core::ffi::c_int = 0;
    let mut nshell_op: ::core::ffi::c_int = 0;
    let mut ncell_op: ::core::ffi::c_int = 0;
    let mut ncd_op: ::core::ffi::c_int = 0;
    let mut ic0_op: ::core::ffi::c_int = 0;
    let mut iscr: ::core::ffi::c_int = 0;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut rc1: ::core::ffi::c_double = 0.;
    let mut rc2: ::core::ffi::c_double = 0.;
    let mut rc3: ::core::ffi::c_double = 0.;
    let mut rc4: ::core::ffi::c_double = 0.;
    let mut rc12: ::core::ffi::c_double = 0.;
    let mut rc34: ::core::ffi::c_double = 0.;
    let mut cx12: ::core::ffi::c_double = 0.;
    let mut cx34: ::core::ffi::c_double = 0.;
    let mut c1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c4: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c12: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34: [::core::ffi::c_double; 3] = [0.; 3];
    let mut c34_off: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc1: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc2: [::core::ffi::c_double; 3] = [0.; 3];
    let mut cc3: [::core::ffi::c_double; 3] = [0.; 3];
    let mut d12: ::core::ffi::c_double = 0.;
    let mut d34: ::core::ffi::c_double = 0.;
    let mut d: ::core::ffi::c_double = 0.;
    let mut f: ::core::ffi::c_int = 0;
    nshell_op = EXX_Index_OP_NShell(natom, atom_rc, atom_v, pvec);
    ncd_op = 2 as ::core::ffi::c_int * nshell_op + 1 as ::core::ffi::c_int;
    ncell_op = ncd_op * ncd_op * ncd_op;
    ic0_op = (ncell_op - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
    ncell = ncd * ncd * ncd;
    ic0 = (ncell - 1 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int;
    nq = 0 as ::core::ffi::c_int;
    iscr = (rc_cut > 1e-10f64) as ::core::ffi::c_int;
    'port_c_scope_11895: {
        iatm1 = 0 as ::core::ffi::c_int;
        while iatm1 < natom {
            'port_c_scope_11903: {
                EXX_Vector_F2C(
                    &raw mut c1 as *mut ::core::ffi::c_double,
                    atom_v.offset((3 as ::core::ffi::c_int * iatm1) as isize)
                        as *const ::core::ffi::c_double,
                    pvec as *const ::core::ffi::c_double,
                );
                rc1 = *atom_rc.offset(iatm1 as isize);
                'port_c_scope_11906: {
                    icell1 = 0 as ::core::ffi::c_int;
                    while icell1 < ncell_op {
                        'port_c_scope_11910: {
                            'port_c_scope_11911: {
                                iatm2 = 0 as ::core::ffi::c_int;
                                while iatm2 < natom {
                                    f = EXX_Index_Cmp_Sites(iatm1, iatm2, icell1, nshell_op);
                                    if !(f > 0 as ::core::ffi::c_int) {
                                        EXX_Vector_F2C_Offsite(
                                            &raw mut c2 as *mut ::core::ffi::c_double,
                                            atom_v
                                                .offset((3 as ::core::ffi::c_int * iatm2) as isize)
                                                as *const ::core::ffi::c_double,
                                            pvec as *const ::core::ffi::c_double,
                                            icell1,
                                            nshell_op,
                                        );
                                        rc2 = *atom_rc.offset(iatm2 as isize);
                                        d12 = EXX_Vector_Distance(
                                            &raw mut c1 as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_double,
                                            &raw mut c2 as *mut ::core::ffi::c_double
                                                as *const ::core::ffi::c_double,
                                        );
                                        if !(d12 > rc1 + rc2) {
                                            EXX_Vector_PAO_Overlap(
                                                rc1,
                                                rc2,
                                                d12,
                                                &raw mut rc12,
                                                &raw mut cx12,
                                            );
                                            c12[0 as ::core::ffi::c_int as usize] = cx12
                                                * c1[0 as ::core::ffi::c_int as usize]
                                                + (1.0f64 - cx12)
                                                    * c2[0 as ::core::ffi::c_int as usize];
                                            c12[1 as ::core::ffi::c_int as usize] = cx12
                                                * c1[1 as ::core::ffi::c_int as usize]
                                                + (1.0f64 - cx12)
                                                    * c2[1 as ::core::ffi::c_int as usize];
                                            c12[2 as ::core::ffi::c_int as usize] = cx12
                                                * c1[2 as ::core::ffi::c_int as usize]
                                                + (1.0f64 - cx12)
                                                    * c2[2 as ::core::ffi::c_int as usize];
                                            'port_c_scope_11926: {
                                                iatm3 = 0 as ::core::ffi::c_int;
                                                while iatm3 < natom {
                                                    'port_c_scope_11930: {
                                                        EXX_Vector_F2C(
                                                            &raw mut c3
                                                                as *mut ::core::ffi::c_double,
                                                            atom_v.offset(
                                                                (3 as ::core::ffi::c_int * iatm3)
                                                                    as isize,
                                                            )
                                                                as *const ::core::ffi::c_double,
                                                            pvec as *const ::core::ffi::c_double,
                                                        );
                                                        rc3 = *atom_rc.offset(iatm3 as isize);
                                                        'port_c_scope_11933: {
                                                            icell2 = 0 as ::core::ffi::c_int;
                                                            while icell2 < ncell_op {
                                                                'port_c_scope_11937: {
                                                                    'port_c_scope_11938: {
                                                                        iatm4 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while iatm4 < natom {
                                                                            f = EXX_Index_Cmp_Sites(
                                                                                iatm3, iatm4,
                                                                                icell2, nshell_op,
                                                                            );
                                                                            if !(f > 0 as ::core::ffi::c_int) {
                                                                                EXX_Vector_F2C_Offsite(
                                                                                    &raw mut c4 as *mut ::core::ffi::c_double,
                                                                                    atom_v.offset((3 as ::core::ffi::c_int * iatm4) as isize)
                                                                                        as *const ::core::ffi::c_double,
                                                                                    pvec as *const ::core::ffi::c_double,
                                                                                    icell2,
                                                                                    nshell_op,
                                                                                );
                                                                                rc4 = *atom_rc.offset(iatm4 as isize);
                                                                                d34 = EXX_Vector_Distance(
                                                                                    &raw mut c3 as *mut ::core::ffi::c_double
                                                                                        as *const ::core::ffi::c_double,
                                                                                    &raw mut c4 as *mut ::core::ffi::c_double
                                                                                        as *const ::core::ffi::c_double,
                                                                                );
                                                                                if !(d34 > rc3 + rc4) {
                                                                                    EXX_Vector_PAO_Overlap(
                                                                                        rc3,
                                                                                        rc4,
                                                                                        d34,
                                                                                        &raw mut rc34,
                                                                                        &raw mut cx34,
                                                                                    );
                                                                                    c34[0 as ::core::ffi::c_int as usize] = cx34
                                                                                        * c3[0 as ::core::ffi::c_int as usize]
                                                                                        + (1.0f64 - cx34) * c4[0 as ::core::ffi::c_int as usize];
                                                                                    c34[1 as ::core::ffi::c_int as usize] = cx34
                                                                                        * c3[1 as ::core::ffi::c_int as usize]
                                                                                        + (1.0f64 - cx34) * c4[1 as ::core::ffi::c_int as usize];
                                                                                    c34[2 as ::core::ffi::c_int as usize] = cx34
                                                                                        * c3[2 as ::core::ffi::c_int as usize]
                                                                                        + (1.0f64 - cx34) * c4[2 as ::core::ffi::c_int as usize];
                                                                                    'port_c_scope_11953: {
                                                                                        let mut current_block_47: u64;
                                                                                        icell3 = 0 as ::core::ffi::c_int;
                                                                                        while icell3 < ncell {
                                                                                            f = EXX_Index_Cmp_OP(
                                                                                                iatm1,
                                                                                                iatm2,
                                                                                                iatm3,
                                                                                                iatm4,
                                                                                                icell1,
                                                                                                icell2,
                                                                                                icell3,
                                                                                                nshell_op,
                                                                                                nshell,
                                                                                            );
                                                                                            if !(f > 0 as ::core::ffi::c_int) {
                                                                                                if iscr != 0 {
                                                                                                    x = (icell3 % ncd - nshell) as ::core::ffi::c_double;
                                                                                                    y = (icell3 / ncd % ncd - nshell) as ::core::ffi::c_double;
                                                                                                    z = (icell3 / ncd / ncd % ncd - nshell)
                                                                                                        as ::core::ffi::c_double;
                                                                                                    cc3[0 as ::core::ffi::c_int as usize] = *pvec
                                                                                                        .offset(0 as ::core::ffi::c_int as isize) * x
                                                                                                        + *pvec.offset(3 as ::core::ffi::c_int as isize) * y
                                                                                                        + *pvec.offset(6 as ::core::ffi::c_int as isize) * z;
                                                                                                    cc3[1 as ::core::ffi::c_int as usize] = *pvec
                                                                                                        .offset(1 as ::core::ffi::c_int as isize) * x
                                                                                                        + *pvec.offset(4 as ::core::ffi::c_int as isize) * y
                                                                                                        + *pvec.offset(7 as ::core::ffi::c_int as isize) * z;
                                                                                                    cc3[2 as ::core::ffi::c_int as usize] = *pvec
                                                                                                        .offset(2 as ::core::ffi::c_int as isize) * x
                                                                                                        + *pvec.offset(5 as ::core::ffi::c_int as isize) * y
                                                                                                        + *pvec.offset(8 as ::core::ffi::c_int as isize) * z;
                                                                                                    c34_off[0 as ::core::ffi::c_int as usize] = c34[0
                                                                                                        as ::core::ffi::c_int as usize]
                                                                                                        + cc3[0 as ::core::ffi::c_int as usize];
                                                                                                    c34_off[1 as ::core::ffi::c_int as usize] = c34[1
                                                                                                        as ::core::ffi::c_int as usize]
                                                                                                        + cc3[1 as ::core::ffi::c_int as usize];
                                                                                                    c34_off[2 as ::core::ffi::c_int as usize] = c34[2
                                                                                                        as ::core::ffi::c_int as usize]
                                                                                                        + cc3[2 as ::core::ffi::c_int as usize];
                                                                                                    d = EXX_Vector_Distance(
                                                                                                        &raw mut c12 as *mut ::core::ffi::c_double
                                                                                                            as *const ::core::ffi::c_double,
                                                                                                        &raw mut c34_off as *mut ::core::ffi::c_double
                                                                                                            as *const ::core::ffi::c_double,
                                                                                                    );
                                                                                                    if d > rc_cut + rc12 + rc34 {
                                                                                                        current_block_47 = 15597372965620363352;
                                                                                                    } else {
                                                                                                        current_block_47 = 14220266465818359136;
                                                                                                    }
                                                                                                } else {
                                                                                                    current_block_47 = 14220266465818359136;
                                                                                                }
                                                                                                match current_block_47 {
                                                                                                    15597372965620363352 => {}
                                                                                                    _ => {
                                                                                                        nq += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            icell3 += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                            }
                                                                            iatm4 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                icell2 += 1;
                                                            }
                                                        }
                                                    }
                                                    iatm3 += 1;
                                                }
                                            }
                                        }
                                    }
                                    iatm2 += 1;
                                }
                            }
                        }
                        icell1 += 1;
                    }
                }
            }
            iatm1 += 1;
        }
    }
    return nq;
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::FILE;
    unsafe extern "C" {
        pub(super) static mut stderr: *mut FILE;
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
