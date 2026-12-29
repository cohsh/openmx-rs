// Original source: source/Allocate_Arrays.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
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
pub const YOUSO10: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
pub const YOUSO26: ::core::ffi::c_int = 61 as ::core::ffi::c_int;
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
pub const GL_Mesh: ::core::ffi::c_int = 300 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Allocate_Arrays(mut wherefrom: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut so: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut Lmax: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut Ndim: ::core::ffi::c_int = 0;
    match wherefrom {
        0 => {
            CGlobals::SpeName = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_11190: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19389: {
                        let fresh0 = &raw mut *CGlobals::SpeName.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(YOUSO10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            CGlobals::SpeBasis = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_11192: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19351: {
                        let fresh1 = &raw mut *CGlobals::SpeBasis.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(YOUSO10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            CGlobals::SpeBasisName = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_11194: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19313: {
                        let fresh2 = &raw mut *CGlobals::SpeBasisName.offset(i as isize);
                        *fresh2 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(YOUSO10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            CGlobals::SpeVPS = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_11196: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19275: {
                        let fresh3 = &raw mut *CGlobals::SpeVPS.offset(i as isize);
                        *fresh3 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(YOUSO10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_AtomicMass = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_11198: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19243: {
                        *CGlobals::Spe_AtomicMass.offset(i as isize) = -1.0f64;
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_MaxL_Basis = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_Num_Basis = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11201: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19191: {
                        let fresh4 = &raw mut *CGlobals::Spe_Num_Basis.offset(i as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul((Supported_MaxL + 1 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_Num_CBasis = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11203: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_19150: {
                        let fresh5 = &raw mut *CGlobals::Spe_Num_CBasis.offset(i as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul((Supported_MaxL + 1 as ::core::ffi::c_int) as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_11204: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::SpeciesNum {
                    'port_c_scope_19101: {
                        'port_c_scope_19102: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= Supported_MaxL {
                                'port_c_scope_19106: {
                                    *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                        .offset(l as isize) = 0 as ::core::ffi::c_int;
                                    *(*CGlobals::Spe_Num_CBasis.offset(p as isize))
                                        .offset(l as isize) = 0 as ::core::ffi::c_int;
                                }
                                l += 1;
                            }
                        }
                    }
                    p += 1;
                }
            }
            CGlobals::Spe_OpenCore_flag = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_11206: {
                p = 0 as ::core::ffi::c_int;
                while p < CGlobals::SpeciesNum {
                    'port_c_scope_19069: {
                        *CGlobals::Spe_OpenCore_flag.offset(p as isize) = 0 as ::core::ffi::c_int;
                    }
                    p += 1;
                }
            }
            CGlobals::Number_of_Electrons_Species = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Spe_Spe2Ban = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Species_Top = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Species_End = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_Snd_Num = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_Snd_Num = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_Rcv_Num = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_Rcv_Num = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_Snd_Num_WK = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_Rcv_Num_WK = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_TopMAN = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_TopMAN = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Snd_DS_NL_Size = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Rcv_DS_NL_Size = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Snd_HFS_Size = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Rcv_HFS_Size = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Snd_Grid_A2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Rcv_Grid_A2B = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Snd_Grid_B2C = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Rcv_Grid_B2C = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Snd_Grid_B2D = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Rcv_Grid_B2D = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Snd_Grid_B_AB2CA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Rcv_Grid_B_AB2CA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Snd_Grid_B_CA2CB = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Rcv_Grid_B_CA2CB = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Snd_Grid_B_AB2C = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_Rcv_Grid_B_AB2C = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::VPS_j_dependency = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::EH0_scaling = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11237: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_18685: {
                        let fresh6 = &raw mut *CGlobals::EH0_scaling.offset(i as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::SpeciesNum as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::SO_factor = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11239: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_18647: {
                        let fresh7 = &raw mut *CGlobals::SO_factor.offset(i as isize);
                        *fresh7 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
        }
        1 => {
            CGlobals::Gxyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 4 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11242: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum + 4 as ::core::ffi::c_int {
                    'port_c_scope_18575: {
                        let fresh8 = &raw mut *CGlobals::Gxyz.offset(i as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(YOUSO26 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_18577: {
                            j = 0 as ::core::ffi::c_int;
                            while j < YOUSO26 {
                                'port_c_scope_18581: {
                                    *(*CGlobals::Gxyz.offset(i as isize)).offset(j as isize) =
                                        0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            num = CGlobals::M_GDIIS_HISTORY + 1 as ::core::ffi::c_int;
            CGlobals::GxyzHistoryIn = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(num as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11245: {
                i = 0 as ::core::ffi::c_int;
                while i < num {
                    'port_c_scope_18464: {
                        let fresh9 = &raw mut *CGlobals::GxyzHistoryIn.offset(i as isize);
                        *fresh9 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum + 4 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_18466: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::atomnum + 4 as ::core::ffi::c_int {
                                'port_c_scope_18470: {
                                    let fresh10 = &raw mut *(*CGlobals::GxyzHistoryIn
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh10 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_18472: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 4 as ::core::ffi::c_int {
                                            'port_c_scope_18476: {
                                                *(*(*CGlobals::GxyzHistoryIn.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize) = 0.0f64;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::GxyzHistoryR = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(num as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11247: {
                i = 0 as ::core::ffi::c_int;
                while i < num {
                    'port_c_scope_18359: {
                        let fresh11 = &raw mut *CGlobals::GxyzHistoryR.offset(i as isize);
                        *fresh11 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum + 4 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_18361: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::atomnum + 4 as ::core::ffi::c_int {
                                'port_c_scope_18365: {
                                    let fresh12 = &raw mut *(*CGlobals::GxyzHistoryR
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh12 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_18367: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 4 as ::core::ffi::c_int {
                                            'port_c_scope_18371: {
                                                *(*(*CGlobals::GxyzHistoryR.offset(i as isize))
                                                    .offset(j as isize))
                                                .offset(k as isize) = 0.0f64;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::His_Gxyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Extrapolated_Charge_History as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11249: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Extrapolated_Charge_History {
                    'port_c_scope_18317: {
                        let fresh13 = &raw mut *CGlobals::His_Gxyz.offset(i as isize);
                        *fresh13 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::atomnum * 3 as ::core::ffi::c_int) as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::atom_Fixed_XYZ = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11251: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_18243: {
                        let fresh14 = &raw mut *CGlobals::atom_Fixed_XYZ.offset(i as isize);
                        *fresh14 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_int;
                        *(*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                        *(*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                        *(*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                            .offset(3 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::Cell_Gxyz = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 4 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11253: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum + 4 as ::core::ffi::c_int {
                    'port_c_scope_18199: {
                        let fresh15 = &raw mut *CGlobals::Cell_Gxyz.offset(i as isize);
                        *fresh15 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::InitN_USpin = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::InitN_DSpin = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_11256: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_18143: {
                        *CGlobals::InitN_USpin.offset(i as isize) = 0.0f64;
                        *CGlobals::InitN_DSpin.offset(i as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            CGlobals::WhatSpecies = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::GridN_Atom = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::RNUM = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::RNUM2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::G2ID = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_G2M = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_G2M = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_11264: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_18012: {
                        *CGlobals::F_G2M.offset(i as isize) = -(1 as ::core::ffi::c_int);
                        *CGlobals::S_G2M.offset(i as isize) = -(1 as ::core::ffi::c_int);
                    }
                    i += 1;
                }
            }
            CGlobals::time_per_atom = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_11266: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    *CGlobals::time_per_atom.offset(i as isize) = 0.0f64;
                    i += 1;
                }
            }
            if CGlobals::Solver == 1 as ::core::ffi::c_int
                || CGlobals::Solver == 5 as ::core::ffi::c_int
                || CGlobals::Solver == 6 as ::core::ffi::c_int
                || CGlobals::Solver == 8 as ::core::ffi::c_int
                || CGlobals::Solver == 11 as ::core::ffi::c_int
            {
                'port_c_scope_17919: {
                    CGlobals::orderN_FNAN = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::orderN_SNAN = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_17578: {
                    CGlobals::Angle0_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::Angle1_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::InitAngle0_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::InitAngle1_Spin = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::Angle0_Orbital = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::Angle1_Orbital = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    CGlobals::InitAngle0_Orbital = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    )
                        as *mut ::core::ffi::c_double;
                    CGlobals::InitAngle1_Orbital = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    )
                        as *mut ::core::ffi::c_double;
                    CGlobals::OrbitalMoment = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_double;
                    'port_c_scope_17588: {
                        i = 0 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_17708: {
                                *CGlobals::Angle0_Spin.offset(i as isize) = 0.0f64;
                                *CGlobals::Angle1_Spin.offset(i as isize) = 0.0f64;
                                *CGlobals::InitAngle0_Spin.offset(i as isize) = 0.0f64;
                                *CGlobals::InitAngle1_Spin.offset(i as isize) = 0.0f64;
                                *CGlobals::Angle0_Orbital.offset(i as isize) = 0.0f64;
                                *CGlobals::Angle1_Orbital.offset(i as isize) = 0.0f64;
                                *CGlobals::InitAngle0_Orbital.offset(i as isize) = 0.0f64;
                                *CGlobals::InitAngle1_Orbital.offset(i as isize) = 0.0f64;
                                *CGlobals::OrbitalMoment.offset(i as isize) = 0.0f64;
                            }
                            i += 1;
                        }
                    }
                    CGlobals::Constraint_SpinAngle = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    )
                        as *mut ::core::ffi::c_int;
                    'port_c_scope_17590: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            *CGlobals::Constraint_SpinAngle.offset(i as isize) =
                                0 as ::core::ffi::c_int;
                            i += 1;
                        }
                    }
                    CGlobals::Orbital_Moment_XYZ = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    )
                        as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_17592: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::atomnum + 1 as ::core::ffi::c_int {
                            'port_c_scope_17631: {
                                let fresh16 =
                                    &raw mut *CGlobals::Orbital_Moment_XYZ.offset(i as isize);
                                *fresh16 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(3 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            i += 1;
                        }
                    }
                    CGlobals::Constraint_OrbitalAngle = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    )
                        as *mut ::core::ffi::c_int;
                    'port_c_scope_17594: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            *CGlobals::Constraint_OrbitalAngle.offset(i as isize) =
                                0 as ::core::ffi::c_int;
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                || 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
                || CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
                || CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_17447: {
                    CGlobals::Hub_U_Basis = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::SpeciesNum as size_t),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_17449: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_17468: {
                                let fresh17 = &raw mut *CGlobals::Hub_U_Basis.offset(i as isize);
                                *fresh17 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (*CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_17470: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17474: {
                                            let fresh18 = &raw mut *(*CGlobals::Hub_U_Basis
                                                .offset(i as isize))
                                            .offset(l as isize);
                                            *fresh18 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        *(*CGlobals::Spe_Num_Basis
                                                            .offset(i as isize))
                                                        .offset(l as isize)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    CGlobals::OrbPol_flag = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                }
            }
            if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
                && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
            {
                'port_c_scope_17245: {
                    CGlobals::Hund_J_Basis = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::SpeciesNum as size_t),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_17247: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_17347: {
                                let fresh19 = &raw mut *CGlobals::Hund_J_Basis.offset(i as isize);
                                *fresh19 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (*CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_17349: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17353: {
                                            let fresh20 = &raw mut *(*CGlobals::Hund_J_Basis
                                                .offset(i as isize))
                                            .offset(l as isize);
                                            *fresh20 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        *(*CGlobals::Spe_Num_Basis
                                                            .offset(i as isize))
                                                        .offset(l as isize)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    CGlobals::Nonzero_UJ = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::SpeciesNum as size_t),
                    )
                        as *mut *mut *mut ::core::ffi::c_int;
                    'port_c_scope_17249: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_17253: {
                                let fresh21 = &raw mut *CGlobals::Nonzero_UJ.offset(i as isize);
                                *fresh21 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (*CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_int;
                                'port_c_scope_17255: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17259: {
                                            let fresh22 = &raw mut *(*CGlobals::Nonzero_UJ
                                                .offset(i as isize))
                                            .offset(l as isize);
                                            *fresh22 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        *(*CGlobals::Spe_Num_Basis
                                                            .offset(i as isize))
                                                        .offset(l as isize)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_int;
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::MD_switch == 4 as ::core::ffi::c_int {
                'port_c_scope_17154: {
                    CGlobals::Hessian = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                (3 as ::core::ffi::c_int * CGlobals::atomnum
                                    + 2 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_17156: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum
                            + 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_17160: {
                                let fresh23 = &raw mut *CGlobals::Hessian.offset(i as isize);
                                *fresh23 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (3 as ::core::ffi::c_int * CGlobals::atomnum
                                                + 2 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_17162: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 3 as ::core::ffi::c_int * CGlobals::atomnum
                                        + 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17166: {
                                            *(*CGlobals::Hessian.offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::MD_switch == 5 as ::core::ffi::c_int {
                'port_c_scope_17063: {
                    CGlobals::InvHessian = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                (3 as ::core::ffi::c_int * CGlobals::atomnum
                                    + 2 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_17065: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum
                            + 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_17069: {
                                let fresh24 = &raw mut *CGlobals::InvHessian.offset(i as isize);
                                *fresh24 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (3 as ::core::ffi::c_int * CGlobals::atomnum
                                                + 2 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_17071: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 3 as ::core::ffi::c_int * CGlobals::atomnum
                                        + 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_17075: {
                                            *(*CGlobals::InvHessian.offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::MD_switch == 6 as ::core::ffi::c_int {
                'port_c_scope_16972: {
                    CGlobals::Hessian = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                (3 as ::core::ffi::c_int * CGlobals::atomnum
                                    + 2 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_16974: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum
                            + 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_16978: {
                                let fresh25 = &raw mut *CGlobals::Hessian.offset(i as isize);
                                *fresh25 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (3 as ::core::ffi::c_int * CGlobals::atomnum
                                                + 2 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_16980: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 3 as ::core::ffi::c_int * CGlobals::atomnum
                                        + 2 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_16984: {
                                            *(*CGlobals::Hessian.offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::MD_switch == 18 as ::core::ffi::c_int {
                'port_c_scope_16881: {
                    CGlobals::Hessian = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                (3 as ::core::ffi::c_int * CGlobals::atomnum
                                    + 11 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                    ) as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_16883: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int * CGlobals::atomnum
                            + 11 as ::core::ffi::c_int
                        {
                            'port_c_scope_16887: {
                                let fresh26 = &raw mut *CGlobals::Hessian.offset(i as isize);
                                *fresh26 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (3 as ::core::ffi::c_int * CGlobals::atomnum
                                                + 11 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                                'port_c_scope_16889: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < 3 as ::core::ffi::c_int * CGlobals::atomnum
                                        + 11 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_16893: {
                                            *(*CGlobals::Hessian.offset(i as isize))
                                                .offset(j as isize) = 0.0f64;
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::Constraint_NCS_switch == 2 as ::core::ffi::c_int {
                'port_c_scope_16861: {
                    CGlobals::InitMagneticMoment = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    )
                        as *mut ::core::ffi::c_double;
                }
            }
            if CGlobals::LNO_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_16829: {
                    CGlobals::LNO_Num = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::LNOs_Num_predefined = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::SpeciesNum as size_t),
                    )
                        as *mut ::core::ffi::c_int;
                }
            }
            if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int {
                'port_c_scope_16658: {
                    CGlobals::CWF_Guiding_AO = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::SpeciesNum as size_t),
                    )
                        as *mut *mut *mut ::core::ffi::c_int;
                    'port_c_scope_16660: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_16697: {
                                let fresh27 = &raw mut *CGlobals::CWF_Guiding_AO.offset(i as isize);
                                *fresh27 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                        .wrapping_mul(
                                            (*CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_int;
                                'port_c_scope_16699: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_16703: {
                                            let fresh28 = &raw mut *(*CGlobals::CWF_Guiding_AO
                                                .offset(i as isize))
                                            .offset(l as isize);
                                            *fresh28 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_int>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        *(*CGlobals::Spe_Num_Basis
                                                            .offset(i as isize))
                                                        .offset(l as isize)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_int;
                                            'port_c_scope_16705: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *(*CGlobals::Spe_Num_Basis
                                                    .offset(i as isize))
                                                .offset(l as isize)
                                                {
                                                    'port_c_scope_16709: {
                                                        *(*(*CGlobals::CWF_Guiding_AO
                                                            .offset(i as isize))
                                                        .offset(l as isize))
                                                        .offset(k as isize) =
                                                            0 as ::core::ffi::c_int;
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    CGlobals::CWF_Num_predefined = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::SpeciesNum as size_t),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_16662: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::SpeciesNum {
                            'port_c_scope_16666: {
                                *CGlobals::CWF_Num_predefined.offset(k as isize) =
                                    1 as ::core::ffi::c_int;
                            }
                            k += 1;
                        }
                    }
                }
            }
        }
        2 => {
            CGlobals::NormK = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Ngrid_NormK + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Spe_Atom_Cut1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Spe_Core_Charge = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::TGN_EH0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::dv_EH0 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::Spe_Num_Mesh_VPS = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_Num_Mesh_PAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_Total_VPS_Pro = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_Num_RVPS = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_PAO_LMAX = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_PAO_Mul = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_WhatAtom = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_Total_NO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Spe_Total_CNO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::FNAN = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::SNAN = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::ONAN = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::zp = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::POLES as size_t),
            ) as *mut dcomplex;
            CGlobals::Ep = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::POLES as size_t),
            ) as *mut dcomplex;
            CGlobals::Rp = malloc(
                (::core::mem::size_of::<dcomplex>() as size_t)
                    .wrapping_mul(CGlobals::POLES as size_t),
            ) as *mut dcomplex;
            if CGlobals::Solver == 11 as ::core::ffi::c_int {
                'port_c_scope_16388: {
                    CGlobals::FNAN_DCLNO = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::SNAN_DCLNO = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                }
            }
            if CGlobals::Solver == 9 as ::core::ffi::c_int {
                'port_c_scope_16213: {
                    CGlobals::ON2_zp =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::ON2_Npoles + 2 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::ON2_Rp =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::ON2_Npoles + 2 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::ON2_method = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                            (CGlobals::ON2_Npoles + 2 as ::core::ffi::c_int) as size_t,
                        ),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::ON2_zp_f =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::ON2_Npoles + 2 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::ON2_Rp_f =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::ON2_Npoles + 2 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::ON2_method_f = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                            (CGlobals::ON2_Npoles + 2 as ::core::ffi::c_int) as size_t,
                        ),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_16220: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::ON2_Npoles + 2 as ::core::ffi::c_int {
                            'port_c_scope_16224: {
                                *CGlobals::ON2_zp.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::ON2_Rp.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::ON2_zp_f.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::ON2_Rp_f.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::ON2_method.offset(i as isize) = 0 as ::core::ffi::c_int;
                                *CGlobals::ON2_method_f.offset(i as isize) =
                                    0 as ::core::ffi::c_int;
                            }
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::Solver == 10 as ::core::ffi::c_int {
                'port_c_scope_15810: {
                    CGlobals::EGAC_Top = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::EGAC_End = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Num_Rcv_HS_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Num_Snd_HS_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Num_Rcv_DM_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Num_Snd_DM_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Top_Index_HS_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Num_Rcv_GA_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Num_Snd_GA_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Top_Index_GA_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Snd_GA_EGAC_Size = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Rcv_GA_EGAC_Size = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Snd_OLP_EGAC_Size = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Rcv_OLP_EGAC_Size = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::G2M_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::G2M_DM_Snd_EGAC = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Snd_DM_EGAC_Size = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::Rcv_DM_EGAC_Size = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                            .wrapping_mul(CGlobals::Num_Procs as size_t),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::EGAC_zp =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::EGAC_Npoles + 202 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::EGAC_Rp =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::EGAC_Npoles + 202 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::EGAC_method = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                            (CGlobals::EGAC_Npoles + 202 as ::core::ffi::c_int) as size_t,
                        ),
                    ) as *mut ::core::ffi::c_int;
                    CGlobals::EGAC_zp_f =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::EGAC_Npoles + 202 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::EGAC_Rp_f =
                        malloc((::core::mem::size_of::<dcomplex>() as size_t).wrapping_mul(
                            (CGlobals::EGAC_Npoles + 202 as ::core::ffi::c_int) as size_t,
                        )) as *mut dcomplex;
                    CGlobals::EGAC_method_f = malloc(
                        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                            (CGlobals::EGAC_Npoles + 202 as ::core::ffi::c_int) as size_t,
                        ),
                    ) as *mut ::core::ffi::c_int;
                    'port_c_scope_15835: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::EGAC_Npoles + 2 as ::core::ffi::c_int {
                            'port_c_scope_15839: {
                                *CGlobals::EGAC_zp.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::EGAC_Rp.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::EGAC_zp_f.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::EGAC_Rp_f.offset(i as isize) = Complex(0.0f64, 0.0f64);
                                *CGlobals::EGAC_method.offset(i as isize) = 0 as ::core::ffi::c_int;
                                *CGlobals::EGAC_method_f.offset(i as isize) =
                                    0 as ::core::ffi::c_int;
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
        3 => {
            if CGlobals::alloc_first[8 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
                'port_c_scope_15708: {
                    'port_c_scope_15709: {
                        ct_AN = 0 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_15782: {
                                free(*CGlobals::natn.offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            ct_AN += 1;
                        }
                    }
                    free(CGlobals::natn as *mut ::core::ffi::c_void);
                    'port_c_scope_15711: {
                        ct_AN = 0 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_15753: {
                                free(*CGlobals::ncn.offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            ct_AN += 1;
                        }
                    }
                    free(CGlobals::ncn as *mut ::core::ffi::c_void);
                    'port_c_scope_15713: {
                        ct_AN = 0 as ::core::ffi::c_int;
                        while ct_AN <= CGlobals::atomnum {
                            'port_c_scope_15724: {
                                free(*CGlobals::Dis.offset(ct_AN as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            ct_AN += 1;
                        }
                    }
                    free(CGlobals::Dis as *mut ::core::ffi::c_void);
                }
            }
            CGlobals::natn = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11305: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_15657: {
                        let fresh29 = &raw mut *CGlobals::natn.offset(ct_AN as isize);
                        *fresh29 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                ((CGlobals::Max_FSNAN as ::core::ffi::c_double
                                    * CGlobals::ScaleSize)
                                    as ::core::ffi::c_int
                                    + 1 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::ncn = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11307: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_15606: {
                        let fresh30 = &raw mut *CGlobals::ncn.offset(ct_AN as isize);
                        *fresh30 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                ((CGlobals::Max_FSNAN as ::core::ffi::c_double
                                    * CGlobals::ScaleSize)
                                    as ::core::ffi::c_int
                                    + 1 as ::core::ffi::c_int)
                                    as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::Dis = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11309: {
                ct_AN = 0 as ::core::ffi::c_int;
                while ct_AN <= CGlobals::atomnum {
                    'port_c_scope_15554: {
                        let fresh31 = &raw mut *CGlobals::Dis.offset(ct_AN as isize);
                        *fresh31 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    ((CGlobals::Max_FSNAN as ::core::ffi::c_double
                                        * CGlobals::ScaleSize)
                                        as ::core::ffi::c_int
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    ct_AN += 1;
                }
            }
            CGlobals::alloc_first[8 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
        4 => {
            if CGlobals::alloc_first[32 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
                'port_c_scope_15277: {
                    'port_c_scope_15278: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_15518: {
                                free(*CGlobals::GridX_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::GridX_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_15280: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_15489: {
                                free(*CGlobals::GridY_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::GridY_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_15282: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_15460: {
                                free(*CGlobals::GridZ_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::GridZ_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_15284: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_15431: {
                                free(*CGlobals::Arho_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::Arho_EH0 as *mut ::core::ffi::c_void);
                    'port_c_scope_15286: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_15402: {
                                free(*CGlobals::Wt_EH0.offset(i as isize)
                                    as *mut ::core::ffi::c_void);
                            }
                            i += 1;
                        }
                    }
                    free(CGlobals::Wt_EH0 as *mut ::core::ffi::c_void);
                    if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                        'port_c_scope_15290: {
                            'port_c_scope_15291: {
                                i = 0 as ::core::ffi::c_int;
                                while i < CGlobals::SpeciesNum {
                                    'port_c_scope_15303: {
                                        'port_c_scope_15304: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < CGlobals::Max_TGN_EH0 {
                                                'port_c_scope_15319: {
                                                    'port_c_scope_15320: {
                                                        l = 0 as ::core::ffi::c_int;
                                                        while l < *CGlobals::Spe_MaxL_Basis
                                                            .offset(i as isize)
                                                            + 1 as ::core::ffi::c_int
                                                        {
                                                            'port_c_scope_15339: {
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
            CGlobals::GridX_EH0 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11314: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_15238: {
                        let fresh32 = &raw mut *CGlobals::GridX_EH0.offset(i as isize);
                        *fresh32 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Max_TGN_EH0 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::GridY_EH0 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11316: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_15199: {
                        let fresh33 = &raw mut *CGlobals::GridY_EH0.offset(i as isize);
                        *fresh33 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Max_TGN_EH0 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::GridZ_EH0 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11318: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_15160: {
                        let fresh34 = &raw mut *CGlobals::GridZ_EH0.offset(i as isize);
                        *fresh34 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Max_TGN_EH0 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::Arho_EH0 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11320: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_15121: {
                        let fresh35 = &raw mut *CGlobals::Arho_EH0.offset(i as isize);
                        *fresh35 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Max_TGN_EH0 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::Wt_EH0 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::SpeciesNum as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11322: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_15082: {
                        let fresh36 = &raw mut *CGlobals::Wt_EH0.offset(i as isize);
                        *fresh36 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Max_TGN_EH0 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_14942: {
                    CGlobals::Arho_EH0_Orb = malloc(
                        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(CGlobals::SpeciesNum as size_t),
                    )
                        as *mut *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_14944: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_14948: {
                                let fresh37 = &raw mut *CGlobals::Arho_EH0_Orb.offset(i as isize);
                                *fresh37 = malloc(
                                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(CGlobals::Max_TGN_EH0 as size_t),
                                )
                                    as *mut *mut *mut ::core::ffi::c_double;
                                'port_c_scope_14950: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::Max_TGN_EH0 {
                                        'port_c_scope_14954: {
                                            let fresh38 = &raw mut *(*CGlobals::Arho_EH0_Orb
                                                .offset(i as isize))
                                            .offset(k as isize);
                                            *fresh38 =
                                                malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            (*CGlobals::Spe_MaxL_Basis
                                                                .offset(i as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_14956: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < *CGlobals::Spe_MaxL_Basis
                                                    .offset(i as isize)
                                                    + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_14960: {
                                                        let fresh39 =
                                                            &raw mut *(*(*CGlobals::Arho_EH0_Orb
                                                                .offset(i as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize);
                                                        *fresh39 = malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    *(*CGlobals::Spe_Num_Basis
                                                                        .offset(i as isize))
                                                                    .offset(l as isize)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            CGlobals::alloc_first[32 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
        5 => {
            CGlobals::MO_kpoint = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::MO_Nkpoint + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11327: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::MO_Nkpoint + 1 as ::core::ffi::c_int {
                    'port_c_scope_14891: {
                        let fresh40 = &raw mut *CGlobals::MO_kpoint.offset(i as isize);
                        *fresh40 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
        }
        6 => {
            CGlobals::Spe_PAO_XV = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11330: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14813: {
                        let fresh41 = &raw mut *CGlobals::Spe_PAO_XV.offset(i as isize);
                        *fresh41 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14815: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize] {
                                *(*CGlobals::Spe_PAO_XV.offset(i as isize)).offset(j as isize) =
                                    0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_PAO_RV = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11332: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14738: {
                        let fresh42 = &raw mut *CGlobals::Spe_PAO_RV.offset(i as isize);
                        *fresh42 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14740: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize] {
                                *(*CGlobals::Spe_PAO_RV.offset(i as isize)).offset(j as isize) =
                                    0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_Atomic_Den = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11334: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14657: {
                        let fresh43 = &raw mut *CGlobals::Spe_Atomic_Den.offset(i as isize);
                        *fresh43 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize]
                                        + 2 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14659: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize]
                                + 2 as ::core::ffi::c_int
                            {
                                *(*CGlobals::Spe_Atomic_Den.offset(i as isize))
                                    .offset(j as isize) = 0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_Atomic_Den2 = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11336: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14576: {
                        let fresh44 = &raw mut *CGlobals::Spe_Atomic_Den2.offset(i as isize);
                        *fresh44 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize]
                                        + 2 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14578: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize]
                                + 2 as ::core::ffi::c_int
                            {
                                *(*CGlobals::Spe_Atomic_Den2.offset(i as isize))
                                    .offset(j as isize) = 0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_PAO_RWF = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(
                        CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                    ),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11338: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14443: {
                        let fresh45 = &raw mut *CGlobals::Spe_PAO_RWF.offset(i as isize);
                        *fresh45 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_14445: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] {
                                'port_c_scope_14449: {
                                    let fresh46 = &raw mut *(*CGlobals::Spe_PAO_RWF
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh46 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [24 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_14451: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::List_YOUSO
                                            [24 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_14455: {
                                                let fresh47 = &raw mut *(*(*CGlobals::Spe_PAO_RWF
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh47 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_RF_Bessel = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(
                        CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                    ),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11340: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14310: {
                        let fresh48 = &raw mut *CGlobals::Spe_RF_Bessel.offset(i as isize);
                        *fresh48 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_14312: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] {
                                'port_c_scope_14316: {
                                    let fresh49 = &raw mut *(*CGlobals::Spe_RF_Bessel
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh49 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [24 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_14318: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::List_YOUSO
                                            [24 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_14322: {
                                                let fresh50 =
                                                    &raw mut *(*(*CGlobals::Spe_RF_Bessel
                                                        .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(k as isize);
                                                *fresh50 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[15 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            k += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
        7 => {
            CGlobals::Spe_VPS_XV = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11343: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14232: {
                        let fresh51 = &raw mut *CGlobals::Spe_VPS_XV.offset(i as isize);
                        *fresh51 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14234: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize] {
                                *(*CGlobals::Spe_VPS_XV.offset(i as isize)).offset(j as isize) =
                                    0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_VPS_RV = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11345: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14157: {
                        let fresh52 = &raw mut *CGlobals::Spe_VPS_RV.offset(i as isize);
                        *fresh52 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14159: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize] {
                                *(*CGlobals::Spe_VPS_RV.offset(i as isize)).offset(j as isize) =
                                    0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_Vna = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11347: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14082: {
                        let fresh53 = &raw mut *CGlobals::Spe_Vna.offset(i as isize);
                        *fresh53 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14084: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize] {
                                *(*CGlobals::Spe_Vna.offset(i as isize)).offset(j as isize) =
                                    0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_VH_Atom = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11349: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_14001: {
                        let fresh54 = &raw mut *CGlobals::Spe_VH_Atom.offset(i as isize);
                        *fresh54 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
                                        + 2 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_14003: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
                                + 2 as ::core::ffi::c_int
                            {
                                *(*CGlobals::Spe_VH_Atom.offset(i as isize)).offset(j as isize) =
                                    0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_Atomic_PCC = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11351: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13920: {
                        let fresh55 = &raw mut *CGlobals::Spe_Atomic_PCC.offset(i as isize);
                        *fresh55 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    (CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
                                        + 2 as ::core::ffi::c_int)
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_13922: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
                                + 2 as ::core::ffi::c_int
                            {
                                *(*CGlobals::Spe_Atomic_PCC.offset(i as isize))
                                    .offset(j as isize) = 0.0f64;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_VNL = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SO_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11353: {
                so = 0 as ::core::ffi::c_int;
                while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_13755: {
                        let fresh56 = &raw mut *CGlobals::Spe_VNL.offset(so as isize);
                        *fresh56 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13757: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                                'port_c_scope_13761: {
                                    let fresh57 = &raw mut *(*CGlobals::Spe_VNL
                                        .offset(so as isize))
                                    .offset(i as isize);
                                    *fresh57 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_13763: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [19 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_13767: {
                                                let fresh58 = &raw mut *(*(*CGlobals::Spe_VNL
                                                    .offset(so as isize))
                                                .offset(i as isize))
                                                .offset(j as isize);
                                                *fresh58 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_13769: {
                                                    k = 0 as ::core::ffi::c_int;
                                                    while k < CGlobals::List_YOUSO
                                                        [22 as ::core::ffi::c_int as usize]
                                                    {
                                                        *(*(*(*CGlobals::Spe_VNL
                                                            .offset(so as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize))
                                                        .offset(k as isize) = 0.0f64;
                                                        k += 1;
                                                    }
                                                }
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    so += 1;
                }
            }
            CGlobals::Spe_VNLE = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SO_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11355: {
                so = 0 as ::core::ffi::c_int;
                while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_13637: {
                        let fresh59 = &raw mut *CGlobals::Spe_VNLE.offset(so as isize);
                        *fresh59 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13639: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                                'port_c_scope_13643: {
                                    let fresh60 = &raw mut *(*CGlobals::Spe_VNLE
                                        .offset(so as isize))
                                    .offset(i as isize);
                                    *fresh60 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_13645: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [19 as ::core::ffi::c_int as usize]
                                        {
                                            *(*(*CGlobals::Spe_VNLE.offset(so as isize))
                                                .offset(i as isize))
                                            .offset(j as isize) = 0.0f64;
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    so += 1;
                }
            }
            CGlobals::Spe_VPS_List = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11357: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13562: {
                        let fresh61 = &raw mut *CGlobals::Spe_VPS_List.offset(i as isize);
                        *fresh61 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_13564: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] {
                                *(*CGlobals::Spe_VPS_List.offset(i as isize)).offset(j as isize) =
                                    0 as ::core::ffi::c_int;
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Spe_NLRF_Bessel = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SO_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11359: {
                so = 0 as ::core::ffi::c_int;
                while so < CGlobals::SO_switch + 1 as ::core::ffi::c_int {
                    'port_c_scope_13425: {
                        let fresh62 = &raw mut *CGlobals::Spe_NLRF_Bessel.offset(so as isize);
                        *fresh62 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_13427: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                                'port_c_scope_13431: {
                                    let fresh63 = &raw mut *(*CGlobals::Spe_NLRF_Bessel
                                        .offset(so as isize))
                                    .offset(i as isize);
                                    *fresh63 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::List_YOUSO
                                                    [19 as ::core::ffi::c_int as usize]
                                                    + 2 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_13433: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j < CGlobals::List_YOUSO
                                            [19 as ::core::ffi::c_int as usize]
                                            + 2 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_13437: {
                                                let fresh64 =
                                                    &raw mut *(*(*CGlobals::Spe_NLRF_Bessel
                                                        .offset(so as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize);
                                                *fresh64 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[15 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                    }
                    so += 1;
                }
            }
            if CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int {
                'port_c_scope_12613: {
                    CGlobals::Projector_VNA = malloc(
                        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12615: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                            'port_c_scope_13251: {
                                let fresh65 = &raw mut *CGlobals::Projector_VNA.offset(i as isize);
                                *fresh65 = malloc(
                                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (CGlobals::List_YOUSO
                                                [35 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut ::core::ffi::c_double;
                                'port_c_scope_13253: {
                                    L = 0 as ::core::ffi::c_int;
                                    while L < CGlobals::List_YOUSO
                                        [35 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_13257: {
                                            let fresh66 = &raw mut *(*CGlobals::Projector_VNA
                                                .offset(i as isize))
                                            .offset(L as isize);
                                            *fresh66 =
                                                malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO
                                                                [34 as ::core::ffi::c_int as usize]
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_13259: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::List_YOUSO
                                                    [34 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_13263: {
                                                        let fresh67 =
                                                            &raw mut *(*(*CGlobals::Projector_VNA
                                                                .offset(i as isize))
                                                            .offset(L as isize))
                                                            .offset(j as isize);
                                                        *fresh67 = malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    CGlobals::List_YOUSO[22
                                                                        as ::core::ffi::c_int
                                                                        as usize]
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                        'port_c_scope_13265: {
                                                            k = 0 as ::core::ffi::c_int;
                                                            while k < CGlobals::List_YOUSO
                                                                [22 as ::core::ffi::c_int as usize]
                                                            {
                                                                *(*(*(*CGlobals::Projector_VNA
                                                                    .offset(i as isize))
                                                                .offset(L as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize) = 0.0f64;
                                                                k += 1;
                                                            }
                                                        }
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        L += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    CGlobals::VNA_proj_ene = malloc(
                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12617: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                            'port_c_scope_13158: {
                                let fresh68 = &raw mut *CGlobals::VNA_proj_ene.offset(i as isize);
                                *fresh68 = malloc(
                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (CGlobals::List_YOUSO
                                                [35 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut ::core::ffi::c_double;
                                'port_c_scope_13160: {
                                    L = 0 as ::core::ffi::c_int;
                                    while L < CGlobals::List_YOUSO
                                        [35 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_13164: {
                                            let fresh69 = &raw mut *(*CGlobals::VNA_proj_ene
                                                .offset(i as isize))
                                            .offset(L as isize);
                                            *fresh69 = malloc(
                                                (::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        CGlobals::List_YOUSO
                                                            [34 as ::core::ffi::c_int as usize]
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut ::core::ffi::c_double;
                                        }
                                        L += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    CGlobals::Spe_VNA_Bessel = malloc(
                        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12619: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                            'port_c_scope_13022: {
                                let fresh70 = &raw mut *CGlobals::Spe_VNA_Bessel.offset(i as isize);
                                *fresh70 = malloc(
                                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                        as size_t)
                                        .wrapping_mul(
                                            (CGlobals::List_YOUSO
                                                [35 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut ::core::ffi::c_double;
                                'port_c_scope_13024: {
                                    L = 0 as ::core::ffi::c_int;
                                    while L < CGlobals::List_YOUSO
                                        [35 as ::core::ffi::c_int as usize]
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_13028: {
                                            let fresh71 = &raw mut *(*CGlobals::Spe_VNA_Bessel
                                                .offset(i as isize))
                                            .offset(L as isize);
                                            *fresh71 =
                                                malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO
                                                                [34 as ::core::ffi::c_int as usize]
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_13030: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j < CGlobals::List_YOUSO
                                                    [34 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_13034: {
                                                        let fresh72 = &raw mut *(*(*CGlobals::Spe_VNA_Bessel
                                                            .offset(i as isize))
                                                        .offset(L as isize))
                                                        .offset(j as isize);
                                                        *fresh72 = malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (GL_Mesh
                                                                        + 2 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    }
                                                    j += 1;
                                                }
                                            }
                                        }
                                        L += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    CGlobals::Spe_CrudeVNA_Bessel = malloc(
                        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                            .wrapping_mul(
                                CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t,
                            ),
                    )
                        as *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12621: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                            'port_c_scope_12975: {
                                let fresh73 =
                                    &raw mut *CGlobals::Spe_CrudeVNA_Bessel.offset(i as isize);
                                *fresh73 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(
                                            (GL_Mesh + 2 as ::core::ffi::c_int) as size_t,
                                        ),
                                )
                                    as *mut ::core::ffi::c_double;
                            }
                            i += 1;
                        }
                    }
                    CGlobals::Spe_ProductRF_Bessel =
                        malloc(
                            (::core::mem::size_of::<
                                *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            >() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_12623: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] {
                            'port_c_scope_12627: {
                                let fresh74 =
                                    &raw mut *CGlobals::Spe_ProductRF_Bessel.offset(i as isize);
                                *fresh74 = malloc(
                                    (::core::mem::size_of::<
                                        *mut *mut *mut *mut *mut ::core::ffi::c_double,
                                    >() as size_t)
                                        .wrapping_mul(
                                            (*CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                                + 1 as ::core::ffi::c_int)
                                                as size_t,
                                        ),
                                )
                                    as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                'port_c_scope_12629: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                        + 1 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_12633: {
                                            let fresh75 =
                                                &raw mut *(*CGlobals::Spe_ProductRF_Bessel
                                                    .offset(i as isize))
                                                .offset(j as isize);
                                            *fresh75 = malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        *(*CGlobals::Spe_Num_Basis
                                                            .offset(i as isize))
                                                        .offset(j as isize)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_12635: {
                                                k = 0 as ::core::ffi::c_int;
                                                while k < *(*CGlobals::Spe_Num_Basis
                                                    .offset(i as isize))
                                                .offset(j as isize)
                                                {
                                                    'port_c_scope_12639: {
                                                        let fresh76 =
                                                            &raw mut *(*(*CGlobals::Spe_ProductRF_Bessel
                                                                .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize);
                                                        *fresh76 = malloc(
                                                            (::core::mem::size_of::<
                                                                *mut *mut *mut ::core::ffi::c_double,
                                                            >() as size_t)
                                                                .wrapping_mul(
                                                                    (*CGlobals::Spe_MaxL_Basis.offset(i as isize)
                                                                        + 1 as ::core::ffi::c_int) as size_t,
                                                                ),
                                                        ) as *mut *mut *mut *mut ::core::ffi::c_double;
                                                        'port_c_scope_12641: {
                                                            l = 0 as ::core::ffi::c_int;
                                                            while l < *CGlobals::Spe_MaxL_Basis
                                                                .offset(i as isize)
                                                                + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_12645: {
                                                                    let fresh77 = &raw mut *(*(*(*CGlobals::Spe_ProductRF_Bessel
                                                                        .offset(i as isize))
                                                                        .offset(j as isize))
                                                                        .offset(k as isize))
                                                                        .offset(l as isize);
                                                                    *fresh77 = malloc(
                                                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                                                            as size_t)
                                                                            .wrapping_mul(
                                                                                *(*CGlobals::Spe_Num_Basis.offset(i as isize)).offset(l as isize)
                                                                                    as size_t,
                                                                            ),
                                                                    ) as *mut *mut *mut ::core::ffi::c_double;
                                                                    if j <= l {
                                                                        'port_c_scope_12759: {
                                                                            Lmax = 2 as ::core::ffi::c_int * l;
                                                                            num = GL_Mesh + 2 as ::core::ffi::c_int;
                                                                        }
                                                                    } else {
                                                                        'port_c_scope_12760: {
                                                                            Lmax = 1 as ::core::ffi::c_int;
                                                                            num = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                    'port_c_scope_12648: {
                                                                        m = 0 as ::core::ffi::c_int;
                                                                        while m < *(*CGlobals::Spe_Num_Basis
                                                                            .offset(i as isize))
                                                                        .offset(l as isize)
                                                                        {
                                                                            'port_c_scope_12652: {
                                                                                let fresh78 = &raw mut *(*(*(*(*CGlobals::Spe_ProductRF_Bessel
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(l as isize))
                                                                                    .offset(m as isize);
                                                                                *fresh78 = malloc(
                                                                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                                                        as size_t)
                                                                                        .wrapping_mul((Lmax + 1 as ::core::ffi::c_int) as size_t),
                                                                                ) as *mut *mut ::core::ffi::c_double;
                                                                                'port_c_scope_12654: {
                                                                                    n = 0 as ::core::ffi::c_int;
                                                                                    while n <= Lmax
                                                                                    {
                                                                                        'port_c_scope_12658: {
                                                                                            let fresh79 = &raw mut *(*(*(*(*(*CGlobals::Spe_ProductRF_Bessel
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(l as isize))
                                                                                                .offset(m as isize))
                                                                                                .offset(n as isize);
                                                                                            *fresh79 = malloc(
                                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                                    .wrapping_mul(num as size_t),
                                                                                            ) as *mut ::core::ffi::c_double;
                                                                                        }
                                                                                        n += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            m += 1;
                                                                        }
                                                                    }
                                                                }
                                                                l += 1;
                                                            }
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                        }
                                        j += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
        8 => {
            CGlobals::Wannier_ProSpeName = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_11363: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12574: {
                        let fresh80 = &raw mut *CGlobals::Wannier_ProSpeName.offset(i as isize);
                        *fresh80 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(YOUSO10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_ProName = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_11365: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12535: {
                        let fresh81 = &raw mut *CGlobals::Wannier_ProName.offset(i as isize);
                        *fresh81 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(YOUSO10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_Pos = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11367: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12497: {
                        let fresh82 = &raw mut *CGlobals::Wannier_Pos.offset(i as isize);
                        *fresh82 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_X_Direction = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11369: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12459: {
                        let fresh83 = &raw mut *CGlobals::Wannier_X_Direction.offset(i as isize);
                        *fresh83 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_Z_Direction = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11371: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12421: {
                        let fresh84 = &raw mut *CGlobals::Wannier_Z_Direction.offset(i as isize);
                        *fresh84 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_Num_Pro = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Wannier_NumL_Pro = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11374: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12372: {
                        let fresh85 = &raw mut *CGlobals::Wannier_NumL_Pro.offset(i as isize);
                        *fresh85 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::WannierPro2SpeciesNum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Wannier_Guide = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11377: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    'port_c_scope_12324: {
                        let fresh86 = &raw mut *CGlobals::Wannier_Guide.offset(i as isize);
                        *fresh86 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Wannier_Func_Num as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_Euler_Rotation_Angle = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            )
                as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11379: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12262: {
                        let fresh87 =
                            &raw mut *CGlobals::Wannier_Euler_Rotation_Angle.offset(i as isize);
                        *fresh87 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_12264: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_12268: {
                                    *(*CGlobals::Wannier_Euler_Rotation_Angle.offset(i as isize))
                                        .offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_RotMat_for_Real_Func = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            )
                as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11381: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12140: {
                        let fresh88 =
                            &raw mut *CGlobals::Wannier_RotMat_for_Real_Func.offset(i as isize);
                        *fresh88 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12142: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 4 as ::core::ffi::c_int {
                                'port_c_scope_12146: {
                                    let fresh89 =
                                        &raw mut *(*CGlobals::Wannier_RotMat_for_Real_Func
                                            .offset(i as isize))
                                        .offset(j as isize);
                                    *fresh89 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (2 as ::core::ffi::c_int * j
                                                    + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12148: {
                                        l = 0 as ::core::ffi::c_int;
                                        while l < 2 as ::core::ffi::c_int * j
                                            + 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_12152: {
                                                let fresh90 =
                                                    &raw mut *(*(*CGlobals::Wannier_RotMat_for_Real_Func
                                                        .offset(i as isize))
                                                    .offset(j as isize))
                                                    .offset(l as isize);
                                                *fresh90 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            (2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int)
                                                                as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                            }
                                            l += 1;
                                        }
                                    }
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_ProName2Num = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::alloc_first[24 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
        9 => {
            CGlobals::Wannier_Select_Matrix = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11386: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_12047: {
                        let fresh91 = &raw mut *CGlobals::Wannier_Select_Matrix.offset(i as isize);
                        *fresh91 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                *CGlobals::Wannier_Num_Pro.offset(i as isize) as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_12049: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *CGlobals::Wannier_Num_Pro.offset(i as isize) {
                                'port_c_scope_12053: {
                                    *(*CGlobals::Wannier_Select_Matrix.offset(i as isize))
                                        .offset(j as isize) = -(1 as ::core::ffi::c_int);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Wannier_Projector_Hybridize_Matrix = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            )
                as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11388: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_11962: {
                        let fresh92 = &raw mut *CGlobals::Wannier_Projector_Hybridize_Matrix
                            .offset(i as isize);
                        *fresh92 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    *CGlobals::Wannier_Num_Pro.offset(i as isize) as size_t
                                ),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_11964: {
                            j = 0 as ::core::ffi::c_int;
                            while j < *CGlobals::Wannier_Num_Pro.offset(i as isize) {
                                'port_c_scope_11968: {
                                    let fresh93 =
                                        &raw mut *(*CGlobals::Wannier_Projector_Hybridize_Matrix
                                            .offset(i as isize))
                                        .offset(j as isize);
                                    *fresh93 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(
                                                *CGlobals::Wannier_Num_Pro.offset(i as isize)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut ::core::ffi::c_double;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::alloc_first[25 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
        10 => {
            CGlobals::AtomGr = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::atnum_AtGr = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::num_AtGr + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Temp_AtGr = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::num_AtGr + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_double;
        }
        11 => {
            CGlobals::NBO_FCenter = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Num_NBO_FCenter + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Num_NHOs = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::NAO_kpoint = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::NAO_Nkpoint + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_11398: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NAO_Nkpoint + 1 as ::core::ffi::c_int {
                    'port_c_scope_11836: {
                        let fresh94 = &raw mut *CGlobals::NAO_kpoint.offset(i as isize);
                        *fresh94 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::rlmax_EC_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_11400: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11802: {
                        *CGlobals::rlmax_EC_NAO.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::rlmax_EC2_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_11402: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11768: {
                        *CGlobals::rlmax_EC2_NAO.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::EKC_core_size_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_11404: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11734: {
                        *CGlobals::EKC_core_size_NAO.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            CGlobals::F_Snd_Num_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_Snd_Num_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_Rcv_Num_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_Rcv_Num_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_TopMAN_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_TopMAN_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::F_G2M_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::S_G2M_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Snd_HFS_Size_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Rcv_HFS_Size_NAO = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_Procs as size_t),
            ) as *mut ::core::ffi::c_int;
        }
        12 => {
            CGlobals::COHP_AtomA = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::COHP_AtomB = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::COHP_CellB1 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::COHP_CellB2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::COHP_CellB3 = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::COHP_num_pairs as size_t),
            ) as *mut ::core::ffi::c_int;
        }
        13 => {
            CGlobals::LNAO_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::LNAO_num as size_t),
            ) as *mut ::core::ffi::c_int;
        }
        14 => {
            CGlobals::LNBO_Atoms = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::LNBO_num as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_11425: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::LNBO_num {
                    'port_c_scope_11503: {
                        let fresh95 = &raw mut *CGlobals::LNBO_Atoms.offset(i as isize);
                        *fresh95 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(5 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
        }
        15 => {
            Ndim =
                CGlobals::Ng1_Rec_Coulomb * CGlobals::Ng1_Rec_Coulomb * CGlobals::Ng1_Rec_Coulomb;
            CGlobals::SVals_Coulomb = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(Ndim as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::SVecs_U_Coulomb = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(Ndim as size_t)
                    .wrapping_mul(Ndim as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::SVecs_V_Coulomb = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(Ndim as size_t)
                    .wrapping_mul(Ndim as size_t),
            ) as *mut ::core::ffi::c_double;
            CGlobals::qgrid_Rec_Coulomb = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Ng1_Rec_Coulomb as size_t),
            ) as *mut ::core::ffi::c_double;
        }
        _ => {}
    };
}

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
        pub(super) static mut FNAN_DCLNO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SNAN_DCLNO: *mut ::core::ffi::c_int;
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
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut F_M2G: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G: *mut ::core::ffi::c_int;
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
        pub(super) static mut GL_Weight: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut GL_Abscissae: [::core::ffi::c_double; 302];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Weight: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut FineGL_Abscissae: [::core::ffi::c_double; 1502];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Weight: [::core::ffi::c_double; 152];
    }
    unsafe extern "C" {
        pub(super) static mut CoarseGL_Abscissae: [::core::ffi::c_double; 152];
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
        pub(super) static mut tv_velocity: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut gtv_FE: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv_FE: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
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
        pub(super) static mut Uxc1: ::core::ffi::c_double;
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
        pub(super) static mut UH1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH2: ::core::ffi::c_double;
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
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uef: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucore: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uhub: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Udc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Utot: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Kerker_factor: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Criterion_MP_Special_Kpt: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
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
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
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
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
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
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut FricFac: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut RandomF: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GB_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NUMPROCS_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MYID_MPI_COMM_WORLD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut alloc_first: [::core::ffi::c_int; 50];
    }
    unsafe extern "C" {
        pub(super) static mut Last_TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OutData_bin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut GeoOpt_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Size_Total_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_stress_flag: ::core::ffi::c_int;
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
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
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
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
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
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut List_YOUSO: [::core::ffi::c_int; 60];
    }
    unsafe extern "C" {
        pub(super) static mut TempNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PreNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TCpyCell: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Runtest_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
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
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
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
        pub(super) static mut neb_type_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NEB_Num_Images: ::core::ffi::c_int;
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
        pub(super) static mut Num_Leb_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_factor_flag: ::core::ffi::c_int;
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
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling_user: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SD_scaling: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_V: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Spin: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mag_Field_Orbital: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut scf_fixed_origin: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut F_VNA_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Vxc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dVHart_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Plot_SuperCells: [::core::ffi::c_int; 3];
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_PAOs2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_KS_states_CWF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_disentangling_Erange: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut COHP_num_pairs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomA: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_AtomB: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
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
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_J: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Orbital: [::core::ffi::c_char; 40];
    }
    unsafe extern "C" {
        pub(super) static mut base_core_hole_penalty_value: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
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
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_near: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_new: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_End: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Top: *mut ::core::ffi::c_int;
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
        pub(super) static mut Top_Index_GA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M2G_JOB_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_Snd_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_OLP_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Snd_GA_EGAC_Size: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Rcv_GA_EGAC_Size: ::core::ffi::c_int;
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
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid3: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Pos: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Guide: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_X_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Z_Direction: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Num_Pro: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_ProName2Num: *mut ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Dis_Conv_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Dis_Mixing_Para: ::core::ffi::c_double;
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
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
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
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut J: [::core::ffi::c_double; 30];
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Snd_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut F_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_TopMAN: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_G2M: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_G2M: *mut ::core::ffi::c_int;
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
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MSpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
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
        pub(super) static mut Max_Num_Snd_Grid_B2D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Num_Rcv_Grid_B2D: ::core::ffi::c_int;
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
        pub(super) static mut ESM_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_switch: ::core::ffi::c_int;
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
        pub(super) static mut n1_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut k1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr6_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut sr8_dftD: ::core::ffi::c_double;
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
        pub(super) static mut a1_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut a2_dftD: ::core::ffi::c_double;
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
        pub(super) static mut na_cols_max: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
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
        pub(super) static mut na_cols2: ::core::ffi::c_int;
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
