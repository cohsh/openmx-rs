// Original source: source/exx.c.
// /*----------------------------------------------------------------------
//   exx.c
//
//   M. Toyoda, 10 Nov. 2009.
// ----------------------------------------------------------------------*/
#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn strncpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
        __n: size_t,
    ) -> *mut ::core::ffi::c_char;
    fn EXX_Error(
        msg: *const ::core::ffi::c_char,
        file: *const ::core::ffi::c_char,
        line: ::core::ffi::c_int,
    );
    fn EXX_Index_OP_NShell(
        natom: ::core::ffi::c_int,
        atom_rc: *const ::core::ffi::c_double,
        atom_v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn EXX_Index_EP_NShell(
        natom: ::core::ffi::c_int,
        atom_rc: *const ::core::ffi::c_double,
        atom_v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
        rc_cut: ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn EXX_Index_OP(
        natom: ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
        atom_rc: *const ::core::ffi::c_double,
        atom_v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
        ap_atm1: *mut ::core::ffi::c_int,
        ap_atm2: *mut ::core::ffi::c_int,
        ap_cell: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn EXX_Index_EP(
        natom: ::core::ffi::c_int,
        nshell: ::core::ffi::c_int,
        atom_rc: *const ::core::ffi::c_double,
        atom_v: *const ::core::ffi::c_double,
        pvec: *const ::core::ffi::c_double,
        rc_cut: ::core::ffi::c_double,
        ep_atom1: *mut ::core::ffi::c_int,
        ep_atom2: *mut ::core::ffi::c_int,
        ep_cell: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
pub type size_t = usize;
pub type __uint16_t = u16;
pub type __uint32_t = u32;
pub type __uint64_t = u64;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct EXX_Struct {
    pub natom: ::core::ffi::c_int,
    pub atom_rc: *mut ::core::ffi::c_double,
    pub atom_v: *mut ::core::ffi::c_double,
    pub atom_nb: *mut ::core::ffi::c_int,
    pub pvec: [::core::ffi::c_double; 9],
    pub nbmax: ::core::ffi::c_int,
    pub w_scr: ::core::ffi::c_double,
    pub rc_cut: ::core::ffi::c_double,
    pub nshell_op: ::core::ffi::c_int,
    pub nop: ::core::ffi::c_int,
    pub op_atom1: *mut ::core::ffi::c_int,
    pub op_atom2: *mut ::core::ffi::c_int,
    pub op_cell: *mut ::core::ffi::c_int,
    pub nshell_ep: ::core::ffi::c_int,
    pub nep: ::core::ffi::c_int,
    pub ep_atom1: *mut ::core::ffi::c_int,
    pub ep_atom2: *mut ::core::ffi::c_int,
    pub ep_cell: *mut ::core::ffi::c_int,
    pub path_cachedir: [::core::ffi::c_char; EXX_PATHLEN as usize],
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

#[no_mangle]
pub unsafe extern "C" fn EXX_New(
    mut natom: ::core::ffi::c_int,
    mut atom_v: *const ::core::ffi::c_double,
    mut atom_sp: *const ::core::ffi::c_int,
    mut nspec: ::core::ffi::c_int,
    mut spec_rc: *const ::core::ffi::c_double,
    mut spec_nb: *const ::core::ffi::c_int,
    mut pvec: *const ::core::ffi::c_double,
    mut w_scr: ::core::ffi::c_double,
    mut rc_cut: ::core::ffi::c_double,
    mut system_type: ::core::ffi::c_int,
    mut cachedir: *const ::core::ffi::c_char,
) -> *mut EXX_t {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut nshell_op: ::core::ffi::c_int = 0;
    let mut nshell_ep: ::core::ffi::c_int = 0;
    let mut nop: ::core::ffi::c_int = 0;
    let mut nep: ::core::ffi::c_int = 0;
    let mut nbmax: ::core::ffi::c_int = 0;
    let mut Port_self: *mut EXX_t = ::core::ptr::null_mut::<EXX_t>();
    Port_self = malloc(::core::mem::size_of::<EXX_t>() as size_t) as *mut EXX_t;
    nbmax = 0 as ::core::ffi::c_int;
    'port_c_scope_8587: {
        i = 0 as ::core::ffi::c_int;
        while i < nspec {
            'port_c_scope_9210: {
                if *spec_nb.offset(i as isize) > nbmax {
                    'port_c_scope_9213: {
                        nbmax = *spec_nb.offset(i as isize);
                    }
                }
            }
            i += 1;
        }
    }
    (*Port_self).atom_rc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(natom as size_t),
    ) as *mut ::core::ffi::c_double;
    (*Port_self).atom_v = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(natom as size_t)
            .wrapping_mul(3 as size_t),
    ) as *mut ::core::ffi::c_double;
    (*Port_self).atom_nb = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(natom as size_t),
    ) as *mut ::core::ffi::c_int;
    (*Port_self).natom = natom;
    (*Port_self).nbmax = nbmax;
    'port_c_scope_8593: {
        i = 0 as ::core::ffi::c_int;
        while i < natom {
            'port_c_scope_9034: {
                *(*Port_self)
                    .atom_v
                    .offset((3 as ::core::ffi::c_int * i + 0 as ::core::ffi::c_int) as isize) =
                    *atom_v
                        .offset((3 as ::core::ffi::c_int * i + 0 as ::core::ffi::c_int) as isize);
                *(*Port_self)
                    .atom_v
                    .offset((3 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize) =
                    *atom_v
                        .offset((3 as ::core::ffi::c_int * i + 1 as ::core::ffi::c_int) as isize);
                *(*Port_self)
                    .atom_v
                    .offset((3 as ::core::ffi::c_int * i + 2 as ::core::ffi::c_int) as isize) =
                    *atom_v
                        .offset((3 as ::core::ffi::c_int * i + 2 as ::core::ffi::c_int) as isize);
                j = *atom_sp.offset(i as isize);
                *(*Port_self).atom_rc.offset(i as isize) = *spec_rc.offset(j as isize);
                *(*Port_self).atom_nb.offset(i as isize) = *spec_nb.offset(j as isize);
            }
            i += 1;
        }
    }
    match system_type {
        EXX_SYSTEM_PERIODIC => {
            nshell_op = EXX_Index_OP_NShell(natom, (*Port_self).atom_rc, (*Port_self).atom_v, pvec);
            nshell_ep = EXX_Index_EP_NShell(
                natom,
                (*Port_self).atom_rc,
                (*Port_self).atom_v,
                pvec,
                rc_cut,
            );
        }
        EXX_SYSTEM_CLUSTER => {
            nshell_op = 0 as ::core::ffi::c_int;
            nshell_ep = 0 as ::core::ffi::c_int;
        }
        _ => {
            EXX_Error(
                b"undefined system_type\0" as *const u8 as *const ::core::ffi::c_char,
                b"exx.c\0" as *const u8 as *const ::core::ffi::c_char,
                131 as ::core::ffi::c_int,
            );
        }
    }
    nop = EXX_Index_OP(
        natom,
        nshell_op,
        (*Port_self).atom_rc,
        (*Port_self).atom_v,
        pvec,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    nep = EXX_Index_EP(
        natom,
        nshell_ep,
        (*Port_self).atom_rc,
        (*Port_self).atom_v,
        pvec,
        rc_cut,
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
        ::core::ptr::null_mut::<::core::ffi::c_int>(),
    );
    (*Port_self).op_atom1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nop as size_t),
    ) as *mut ::core::ffi::c_int;
    (*Port_self).op_atom2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nop as size_t),
    ) as *mut ::core::ffi::c_int;
    (*Port_self).op_cell = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nop as size_t),
    ) as *mut ::core::ffi::c_int;
    (*Port_self).ep_atom1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nep as size_t),
    ) as *mut ::core::ffi::c_int;
    (*Port_self).ep_atom2 = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nep as size_t),
    ) as *mut ::core::ffi::c_int;
    (*Port_self).ep_cell = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(nep as size_t),
    ) as *mut ::core::ffi::c_int;
    EXX_Index_OP(
        natom,
        nshell_op,
        (*Port_self).atom_rc,
        (*Port_self).atom_v,
        pvec,
        (*Port_self).op_atom1,
        (*Port_self).op_atom2,
        (*Port_self).op_cell,
    );
    EXX_Index_EP(
        natom,
        nshell_ep,
        (*Port_self).atom_rc,
        (*Port_self).atom_v,
        pvec,
        rc_cut,
        (*Port_self).ep_atom1,
        (*Port_self).ep_atom2,
        (*Port_self).ep_cell,
    );
    'port_c_scope_8605: {
        i = 0 as ::core::ffi::c_int;
        while i < 9 as ::core::ffi::c_int {
            'port_c_scope_8676: {
                (*Port_self).pvec[i as usize] = *pvec.offset(i as isize);
            }
            i += 1;
        }
    }
    (*Port_self).w_scr = w_scr;
    (*Port_self).rc_cut = rc_cut;
    (*Port_self).nshell_op = nshell_op;
    (*Port_self).nop = nop;
    (*Port_self).nshell_ep = nshell_ep;
    (*Port_self).nep = nep;
    strncpy(
        &raw mut (*Port_self).path_cachedir as *mut ::core::ffi::c_char,
        cachedir,
        EXX_PATHLEN as size_t,
    );
    return Port_self;
}

pub const EXX_SYSTEM_PERIODIC: ::core::ffi::c_int = 1;
pub const EXX_SYSTEM_CLUSTER: ::core::ffi::c_int = 2;
pub const EXX_PATHLEN: ::core::ffi::c_int = 256 as ::core::ffi::c_int;
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// `self` cannot be a Rust function argument (nor r#self). Raw-pointer receivers keep the
// original spelling and the C calling convention; #[no_mangle] keeps each C symbol.
pub trait Port_EXX_self: Sized {
    unsafe extern "C" fn EXX_natom(self) -> ::core::ffi::c_int;
    unsafe extern "C" fn EXX_atom_rc(self) -> *const ::core::ffi::c_double;
    unsafe extern "C" fn EXX_atom_v(self) -> *const ::core::ffi::c_double;
    unsafe extern "C" fn EXX_atom_nb(self) -> *const ::core::ffi::c_int;
    unsafe extern "C" fn EXX_pvec(self) -> *const ::core::ffi::c_double;
    unsafe extern "C" fn EXX_w_scr(self) -> ::core::ffi::c_double;
    unsafe extern "C" fn EXX_rc_cut(self) -> ::core::ffi::c_double;
    unsafe extern "C" fn EXX_nbmax(self) -> ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Number_of_OP_Shells(self) -> ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Number_of_OP(self) -> ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Array_OP_Atom1(self) -> *const ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Array_OP_Atom2(self) -> *const ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Array_OP_Cell(self) -> *const ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Number_of_EP_Shells(self) -> ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Number_of_EP(self) -> ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Array_EP_Atom1(self) -> *const ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Array_EP_Atom2(self) -> *const ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Array_EP_Cell(self) -> *const ::core::ffi::c_int;
    unsafe extern "C" fn EXX_CacheDir(self) -> *const ::core::ffi::c_char;
    unsafe extern "C" fn EXX_Find_OP(
        self,
        iatom1: ::core::ffi::c_int,
        iatom2: ::core::ffi::c_int,
        iR_x: ::core::ffi::c_int,
        iR_y: ::core::ffi::c_int,
        iR_z: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    unsafe extern "C" fn EXX_Find_EP(
        self,
        iatom1: ::core::ffi::c_int,
        iatom2: ::core::ffi::c_int,
        iR_x: ::core::ffi::c_int,
        iR_y: ::core::ffi::c_int,
        iR_z: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
}
impl Port_EXX_self for *const EXX_t {
    #[no_mangle]
    unsafe extern "C" fn EXX_natom(self) -> ::core::ffi::c_int {
        return (*self).natom;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_atom_rc(self) -> *const ::core::ffi::c_double {
        return (*self).atom_rc;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_atom_v(self) -> *const ::core::ffi::c_double {
        return (*self).atom_v;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_atom_nb(self) -> *const ::core::ffi::c_int {
        return (*self).atom_nb;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_pvec(self) -> *const ::core::ffi::c_double {
        return &raw const (*self).pvec as *const ::core::ffi::c_double;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_w_scr(self) -> ::core::ffi::c_double {
        return (*self).w_scr;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_rc_cut(self) -> ::core::ffi::c_double {
        return (*self).rc_cut;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_nbmax(self) -> ::core::ffi::c_int {
        return (*self).nbmax;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Number_of_OP_Shells(self) -> ::core::ffi::c_int {
        return (*self).nshell_op;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Number_of_OP(self) -> ::core::ffi::c_int {
        return (*self).nop;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Array_OP_Atom1(self) -> *const ::core::ffi::c_int {
        return (*self).op_atom1;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Array_OP_Atom2(self) -> *const ::core::ffi::c_int {
        return (*self).op_atom2;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Array_OP_Cell(self) -> *const ::core::ffi::c_int {
        return (*self).op_cell;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Number_of_EP_Shells(self) -> ::core::ffi::c_int {
        return (*self).nshell_ep;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Number_of_EP(self) -> ::core::ffi::c_int {
        return (*self).nep;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Array_EP_Atom1(self) -> *const ::core::ffi::c_int {
        return (*self).ep_atom1;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Array_EP_Atom2(self) -> *const ::core::ffi::c_int {
        return (*self).ep_atom2;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Array_EP_Cell(self) -> *const ::core::ffi::c_int {
        return (*self).ep_cell;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_CacheDir(self) -> *const ::core::ffi::c_char {
        return &raw const (*self).path_cachedir as *const ::core::ffi::c_char;
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Find_OP(
        self,
        mut iatom1: ::core::ffi::c_int,
        mut iatom2: ::core::ffi::c_int,
        mut iR_x: ::core::ffi::c_int,
        mut iR_y: ::core::ffi::c_int,
        mut iR_z: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int {
        let mut i: ::core::ffi::c_int = 0;
        let mut nop: ::core::ffi::c_int = 0;
        let mut nshell: ::core::ffi::c_int = 0;
        let mut ncd: ::core::ffi::c_int = 0;
        let mut iR_max: ::core::ffi::c_int = 0;
        let mut icell: ::core::ffi::c_int = 0;
        let mut op_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
        let mut op_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
        let mut op_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
        nop = Port_EXX_self::EXX_Number_of_OP(self);
        nshell = Port_EXX_self::EXX_Number_of_OP_Shells(self);
        ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
        op_atom1 = Port_EXX_self::EXX_Array_OP_Atom1(self);
        op_atom2 = Port_EXX_self::EXX_Array_OP_Atom2(self);
        op_cell = Port_EXX_self::EXX_Array_OP_Cell(self);
        iR_max = abs(iR_x);
        if abs(iR_y) > iR_max {
            'port_c_scope_9714: {
                iR_max = abs(iR_y);
            }
        }
        if abs(iR_z) > iR_max {
            'port_c_scope_9696: {
                iR_max = abs(iR_z);
            }
        }
        if iR_max > nshell {
            'port_c_scope_9686: {
                return -(1 as ::core::ffi::c_int);
            }
        }
        icell = iR_x + nshell + (iR_y + nshell) * ncd + (iR_z + nshell) * ncd * ncd;
        'port_c_scope_9596: {
            i = 0 as ::core::ffi::c_int;
            while i < nop {
                'port_c_scope_9603: {
                    if iatom1 == *op_atom1.offset(i as isize)
                        && iatom2 == *op_atom2.offset(i as isize)
                        && icell == *op_cell.offset(i as isize)
                    {
                        'port_c_scope_9606: {
                            return i;
                        }
                    }
                }
                i += 1;
            }
        }
        return -(1 as ::core::ffi::c_int);
    }
    #[no_mangle]
    unsafe extern "C" fn EXX_Find_EP(
        self,
        mut iatom1: ::core::ffi::c_int,
        mut iatom2: ::core::ffi::c_int,
        mut iR_x: ::core::ffi::c_int,
        mut iR_y: ::core::ffi::c_int,
        mut iR_z: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int {
        let mut i: ::core::ffi::c_int = 0;
        let mut nep: ::core::ffi::c_int = 0;
        let mut nshell: ::core::ffi::c_int = 0;
        let mut ncd: ::core::ffi::c_int = 0;
        let mut iR_max: ::core::ffi::c_int = 0;
        let mut icell: ::core::ffi::c_int = 0;
        let mut ep_atom1: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
        let mut ep_atom2: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
        let mut ep_cell: *const ::core::ffi::c_int = ::core::ptr::null::<::core::ffi::c_int>();
        nep = Port_EXX_self::EXX_Number_of_EP(self);
        nshell = Port_EXX_self::EXX_Number_of_EP_Shells(self);
        ncd = 2 as ::core::ffi::c_int * nshell + 1 as ::core::ffi::c_int;
        ep_atom1 = Port_EXX_self::EXX_Array_EP_Atom1(self);
        ep_atom2 = Port_EXX_self::EXX_Array_EP_Atom2(self);
        ep_cell = Port_EXX_self::EXX_Array_EP_Cell(self);
        iR_max = abs(iR_x);
        if abs(iR_y) > iR_max {
            'port_c_scope_9921: {
                iR_max = abs(iR_y);
            }
        }
        if abs(iR_z) > iR_max {
            'port_c_scope_9904: {
                iR_max = abs(iR_z);
            }
        }
        if iR_max > nshell {
            'port_c_scope_9894: {
                return -(1 as ::core::ffi::c_int);
            }
        }
        icell = iR_x + nshell + (iR_y + nshell) * ncd + (iR_z + nshell) * ncd * ncd;
        'port_c_scope_9804: {
            i = 0 as ::core::ffi::c_int;
            while i < nep {
                'port_c_scope_9811: {
                    if iatom1 == *ep_atom1.offset(i as isize)
                        && iatom2 == *ep_atom2.offset(i as isize)
                        && icell == *ep_cell.offset(i as isize)
                    {
                        'port_c_scope_9814: {
                            return i;
                        }
                    }
                }
                i += 1;
            }
        }
        return -(1 as ::core::ffi::c_int);
    }
}
pub trait Port_EXX_mut_self: Sized {
    unsafe extern "C" fn EXX_Free(self);
}
impl Port_EXX_mut_self for *mut EXX_t {
    #[no_mangle]
    unsafe extern "C" fn EXX_Free(self) {
        if !self.is_null() {
            'port_c_scope_9256: {
                if !(*self).atom_rc.is_null() {
                    'port_c_scope_9387: {
                        free((*self).atom_rc as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).atom_v.is_null() {
                    'port_c_scope_9373: {
                        free((*self).atom_v as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).atom_nb.is_null() {
                    'port_c_scope_9359: {
                        free((*self).atom_nb as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).op_atom1.is_null() {
                    'port_c_scope_9345: {
                        free((*self).op_atom1 as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).op_atom2.is_null() {
                    'port_c_scope_9331: {
                        free((*self).op_atom2 as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).op_cell.is_null() {
                    'port_c_scope_9317: {
                        free((*self).op_cell as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).ep_atom1.is_null() {
                    'port_c_scope_9303: {
                        free((*self).ep_atom1 as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).ep_atom2.is_null() {
                    'port_c_scope_9289: {
                        free((*self).ep_atom2 as *mut ::core::ffi::c_void);
                    }
                }
                if !(*self).ep_cell.is_null() {
                    'port_c_scope_9275: {
                        free((*self).ep_cell as *mut ::core::ffi::c_void);
                    }
                }
                free(self as *mut ::core::ffi::c_void);
            }
        }
    }
}

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    #[no_mangle]
    pub static mut g_exx_skip1: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut g_exx_skip2: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut g_exx_cachedir: [::core::ffi::c_char; super::EXX_PATHLEN as usize] =
        [0; super::EXX_PATHLEN as usize];
    #[no_mangle]
    pub static mut g_exx_liberi_lmax: ::core::ffi::c_int = 20 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut g_exx_liberi_ngrid: ::core::ffi::c_int = 1024 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut g_exx_liberi_ngl: ::core::ffi::c_int = 100 as ::core::ffi::c_int;
    #[no_mangle]
    pub static mut g_exx_rc_cut: ::core::ffi::c_double = -1.0f64;
    #[no_mangle]
    pub static mut g_exx_w_scr: ::core::ffi::c_double = -1.0f64;
}
