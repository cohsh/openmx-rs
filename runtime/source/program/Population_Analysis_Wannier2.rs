// Original source: source/Population_Analysis_Wannier2.c.
// /**********************************************************************
//   Population_Analysis_Wannier.c:
//
//   Population analysis based on atomic orbitals resembling Wannier functions
//
//   Log of Population_Analysis_Wannier.c:
//
//      03/June/2017 Started development by Taisuke Ozaki
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn printf(__format: *const ::core::ffi::c_char, ...) -> ::core::ffi::c_int;
    fn sprintf(
        __s: *mut ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fscanf(__stream: *mut FILE, __format: *const ::core::ffi::c_char, ...)
        -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn fnjoint2(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
        name4: *mut ::core::ffi::c_char,
    );

    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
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
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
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
pub type Type_DS_VNA = ::core::ffi::c_float;
pub type Type_Orbs_Grid = ::core::ffi::c_float;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dcomplex {
    pub r: ::core::ffi::c_double,
    pub i: ::core::ffi::c_double,
}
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
pub const Supported_MaxL: ::core::ffi::c_int = 4 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn Population_Analysis_Wannier2(mut argv: *mut *mut ::core::ffi::c_char) {
    let mut spe: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut max_occupied_N: ::core::ffi::c_int = 0;
    let mut Number_VPS: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut ind: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut Nto: ::core::ffi::c_int = 0;
    let mut dim: ::core::ffi::c_int = 0;
    let mut ita: ::core::ffi::c_int = 0;
    let mut ocupied_flag: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut NVPS: [::core::ffi::c_int; 20] = [0; 20];
    let mut LVPS: [::core::ffi::c_int; 20] = [0; 20];
    let mut Num_L_channels: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Num_vOrbs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut atom_targeted_orbital: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut orbital_targeted_orbital: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut spe_targeted_orbital: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut OcpN: [[::core::ffi::c_double; 8]; 7] = [[0.; 8]; 7];
    let mut dum1: ::core::ffi::c_double = 0.;
    let mut dum2: ::core::ffi::c_double = 0.;
    let mut ExtVPS: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".vps\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut DirVPS: [::core::ffi::c_char; 500] = [0; 500];
    let mut FN_VPS: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    Num_L_channels = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::real_SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_10540: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_23378: {
                let fresh0 = &raw mut *Num_L_channels.offset(spe as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(10 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_23380: {
                    l = 0 as ::core::ffi::c_int;
                    while l < 10 as ::core::ffi::c_int {
                        *(*Num_L_channels.offset(spe as isize)).offset(l as isize) =
                            0 as ::core::ffi::c_int;
                        l += 1;
                    }
                }
            }
            spe += 1;
        }
    }
    Num_vOrbs = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::real_SpeciesNum as size_t),
    ) as *mut ::core::ffi::c_int;
    sprintf(
        &raw mut DirVPS as *mut ::core::ffi::c_char,
        b"%s/VPS/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFT_DATA_PATH as *mut ::core::ffi::c_char,
    );
    'port_c_scope_10543: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_22765: {
                'port_c_scope_22766: {
                    n = 1 as ::core::ffi::c_int;
                    while n <= 6 as ::core::ffi::c_int {
                        'port_c_scope_23312: {
                            'port_c_scope_23313: {
                                l = 0 as ::core::ffi::c_int;
                                while l < n {
                                    'port_c_scope_23317: {
                                        OcpN[n as usize][l as usize] = 0.0f64;
                                    }
                                    l += 1;
                                }
                            }
                        }
                        n += 1;
                    }
                }
                fnjoint2(
                    &raw mut DirVPS as *mut ::core::ffi::c_char,
                    *CGlobals::SpeVPS.offset(spe as isize) as *mut ::core::ffi::c_char,
                    &raw mut ExtVPS as *mut ::core::ffi::c_char,
                    &raw mut FN_VPS as *mut ::core::ffi::c_char,
                );
                input_open(&raw mut FN_VPS as *mut ::core::ffi::c_char);
                input_int(
                    b"max.occupied.N\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut max_occupied_N,
                    0 as ::core::ffi::c_int,
                );
                ocupied_flag = 0 as ::core::ffi::c_int;
                if max_occupied_N == 0 as ::core::ffi::c_int {
                    'port_c_scope_23244: {
                        input_int(
                            b"max.ocupied.N\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut max_occupied_N,
                            0 as ::core::ffi::c_int,
                        );
                        ocupied_flag = 1 as ::core::ffi::c_int;
                    }
                }
                if ocupied_flag == 0 as ::core::ffi::c_int {
                    'port_c_scope_22975: {
                        fp = input_find(
                            b"<occupied.electrons\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if !fp.is_null() {
                            'port_c_scope_23114: {
                                'port_c_scope_23115: {
                                    n = 1 as ::core::ffi::c_int;
                                    while n <= max_occupied_N {
                                        'port_c_scope_23149: {
                                            fscanf(
                                                fp,
                                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut i,
                                            );
                                            if i != n {
                                                'port_c_scope_23184: {
                                                    printf(
                                                        b"\n**** Error message in Population_Analysis_Wannier ****\n\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                    );
                                                    printf(
                                                        b"!! Format error in occupied.electrons !!\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    MPI_Finalize();
                                                    exit(0 as ::core::ffi::c_int);
                                                }
                                            }
                                            'port_c_scope_23152: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < n {
                                                    'port_c_scope_23156: {
                                                        fscanf(
                                                            fp,
                                                            b"%lf\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            (&raw mut *(&raw mut OcpN
                                                                as *mut [::core::ffi::c_double; 8])
                                                                .offset(n as isize)
                                                                as *mut ::core::ffi::c_double)
                                                                .offset(l as isize)
                                                                as *mut ::core::ffi::c_double,
                                                        );
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                        n += 1;
                                    }
                                }
                                if input_last(
                                    b"occupied.electrons>\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                ) == 0
                                {
                                    'port_c_scope_23118: {
                                        printf(
                                            b"\n**** Error message in Population_Analysis_Wannier ****\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        printf(
                                            b"!! Format error for occupied.electrons !!\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        MPI_Finalize();
                                        exit(0 as ::core::ffi::c_int);
                                    }
                                }
                            }
                        }
                    }
                } else {
                    'port_c_scope_22976: {
                        fp = input_find(
                            b"<ocupied.electrons\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if !fp.is_null() {
                            'port_c_scope_22979: {
                                'port_c_scope_22980: {
                                    n = 1 as ::core::ffi::c_int;
                                    while n <= max_occupied_N {
                                        'port_c_scope_23018: {
                                            fscanf(
                                                fp,
                                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut i,
                                            );
                                            if i != n {
                                                'port_c_scope_23054: {
                                                    printf(
                                                        b"\n**** Error message in Population_Analysis_Wannier ****\n\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                    );
                                                    printf(
                                                        b"!! Format error in occupied.electrons !!\n\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                    );
                                                    MPI_Finalize();
                                                    exit(0 as ::core::ffi::c_int);
                                                }
                                            }
                                            'port_c_scope_23021: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < n {
                                                    'port_c_scope_23025: {
                                                        fscanf(
                                                            fp,
                                                            b"%lf\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            (&raw mut *(&raw mut OcpN
                                                                as *mut [::core::ffi::c_double; 8])
                                                                .offset(n as isize)
                                                                as *mut ::core::ffi::c_double)
                                                                .offset(l as isize)
                                                                as *mut ::core::ffi::c_double,
                                                        );
                                                    }
                                                    l += 1;
                                                }
                                            }
                                        }
                                        n += 1;
                                    }
                                }
                                if input_last(
                                    b"ocupied.electrons>\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                ) == 0
                                {
                                    'port_c_scope_22983: {
                                        printf(
                                            b"\n**** Error message in Population_Analysis_Wannier ****\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        printf(
                                            b"!! Format error for occupied.electrons !!\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        MPI_Finalize();
                                        exit(0 as ::core::ffi::c_int);
                                    }
                                }
                            }
                        }
                    }
                }
                input_int(
                    b"number.vps\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut Number_VPS,
                    0 as ::core::ffi::c_int,
                );
                fp = input_find(b"<pseudo.NandL\0" as *const u8 as *const ::core::ffi::c_char);
                if !fp.is_null() {
                    'port_c_scope_22894: {
                        'port_c_scope_22895: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Number_VPS {
                                'port_c_scope_22899: {
                                    fscanf(
                                        fp,
                                        b"%d %d %d %lf %lf\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut j,
                                        (&raw mut NVPS as *mut ::core::ffi::c_int)
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_int,
                                        (&raw mut LVPS as *mut ::core::ffi::c_int)
                                            .offset(i as isize)
                                            as *mut ::core::ffi::c_int,
                                        &raw mut dum1,
                                        &raw mut dum2,
                                    );
                                }
                                i += 1;
                            }
                        }
                    }
                }
                'port_c_scope_22775: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Number_VPS {
                        'port_c_scope_22833: {
                            n = NVPS[i as usize];
                            l = LVPS[i as usize];
                            if 0.0f64 < OcpN[n as usize][l as usize] {
                                let fresh1 = &raw mut *(*Num_L_channels.offset(spe as isize))
                                    .offset(l as isize);
                                *fresh1 += 1;
                            }
                        }
                        i += 1;
                    }
                }
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_22777: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= 5 as ::core::ffi::c_int {
                        'port_c_scope_22798: {
                            num += *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                                * (2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int);
                        }
                        l += 1;
                    }
                }
                *Num_vOrbs.offset(spe as isize) = num;
                input_close();
            }
            spe += 1;
        }
    }
    spe_targeted_orbital = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::real_SpeciesNum as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    'port_c_scope_10545: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_22722: {
                let fresh2 = &raw mut *spe_targeted_orbital.offset(spe as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(*Num_vOrbs.offset(spe as isize) as size_t),
                ) as *mut ::core::ffi::c_int;
            }
            spe += 1;
        }
    }
    'port_c_scope_10546: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_22583: {
                ind = 0 as ::core::ffi::c_int;
                ita = 0 as ::core::ffi::c_int;
                'port_c_scope_22586: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= Supported_MaxL {
                        'port_c_scope_22590: {
                            j = 0 as ::core::ffi::c_int;
                            'port_c_scope_22592: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                                {
                                    'port_c_scope_22638: {
                                        'port_c_scope_22639: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_22643: {
                                                    *(*spe_targeted_orbital.offset(spe as isize))
                                                        .offset(ita as isize) = ind + j;
                                                    ita += 1;
                                                    j += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            'port_c_scope_22593: {
                                mul = 0 as ::core::ffi::c_int;
                                while mul
                                    < *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                        .offset(l as isize)
                                {
                                    'port_c_scope_22597: {
                                        'port_c_scope_22598: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_22602: {
                                                    ind += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    mul += 1;
                                }
                            }
                        }
                        l += 1;
                    }
                }
            }
            spe += 1;
        }
    }
    dim = 0 as ::core::ffi::c_int;
    'port_c_scope_10548: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_22550: {
                spe = *CGlobals::WhatSpecies.offset(i as isize);
                dim += *CGlobals::Spe_Total_CNO.offset(spe as isize);
            }
            i += 1;
        }
    }
    num = 0 as ::core::ffi::c_int;
    'port_c_scope_10550: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_22517: {
                spe = *CGlobals::WhatSpecies.offset(i as isize);
                num += *Num_vOrbs.offset(spe as isize);
            }
            i += 1;
        }
    }
    Nto = num;
    atom_targeted_orbital = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(dim as size_t),
    ) as *mut ::core::ffi::c_int;
    orbital_targeted_orbital = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(dim as size_t),
    ) as *mut ::core::ffi::c_int;
    ita = 0 as ::core::ffi::c_int;
    'port_c_scope_10555: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_22292: {
                spe = *CGlobals::WhatSpecies.offset(i as isize);
                ind = 0 as ::core::ffi::c_int;
                'port_c_scope_22295: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= Supported_MaxL {
                        'port_c_scope_22299: {
                            if *(*CGlobals::Spe_Num_CBasis.offset(spe as isize)).offset(l as isize)
                                < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                            {
                                'port_c_scope_22415: {
                                    printf(
                                        b"\n**** Error message in Population_Analysis_Wannier ****\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    printf(
                                        b"  Spe_Num_CBasis[spe][l] is smaller than Num_L_channels[spe][l].\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    MPI_Finalize();
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                            j = 0 as ::core::ffi::c_int;
                            'port_c_scope_22302: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                                {
                                    'port_c_scope_22348: {
                                        'port_c_scope_22349: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_22353: {
                                                    *atom_targeted_orbital.offset(ita as isize) = i;
                                                    *orbital_targeted_orbital
                                                        .offset(ita as isize) = ind + j;
                                                    ita += 1;
                                                    j += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            'port_c_scope_22303: {
                                mul = 0 as ::core::ffi::c_int;
                                while mul
                                    < *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                        .offset(l as isize)
                                {
                                    'port_c_scope_22307: {
                                        'port_c_scope_22308: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_22312: {
                                                    ind += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    mul += 1;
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
    'port_c_scope_10556: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_22088: {
                spe = *CGlobals::WhatSpecies.offset(i as isize);
                ind = 0 as ::core::ffi::c_int;
                'port_c_scope_22091: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= Supported_MaxL {
                        'port_c_scope_22095: {
                            if *(*CGlobals::Spe_Num_CBasis.offset(spe as isize)).offset(l as isize)
                                < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                            {
                                'port_c_scope_22217: {
                                    printf(
                                        b"\n**** Error message in Population_Analysis_Wannier ****\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    printf(
                                        b"  Spe_Num_CBasis[spe][l] is smaller than Num_L_channels[spe][l].\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                    MPI_Finalize();
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                            'port_c_scope_22097: {
                                mul = 0 as ::core::ffi::c_int;
                                while mul
                                    < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                                {
                                    'port_c_scope_22178: {
                                        'port_c_scope_22179: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_22183: {
                                                    ind += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    mul += 1;
                                }
                            }
                            'port_c_scope_22098: {
                                mul = *(*Num_L_channels.offset(spe as isize)).offset(l as isize);
                                while mul
                                    < *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                        .offset(l as isize)
                                {
                                    'port_c_scope_22102: {
                                        'port_c_scope_22103: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_22107: {
                                                    *atom_targeted_orbital.offset(ita as isize) = i;
                                                    *orbital_targeted_orbital
                                                        .offset(ita as isize) = ind;
                                                    ita += 1;
                                                    ind += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    mul += 1;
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
    Copy_OLP_DM();
    Opt_Object_Function(
        Nto,
        atom_targeted_orbital,
        orbital_targeted_orbital,
        spe_targeted_orbital,
        Num_vOrbs,
    );
    'port_c_scope_10559: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_11212: {
                free(*Num_L_channels.offset(spe as isize) as *mut ::core::ffi::c_void);
            }
            spe += 1;
        }
    }
    free(Num_L_channels as *mut ::core::ffi::c_void);
    free(Num_vOrbs as *mut ::core::ffi::c_void);
    free(atom_targeted_orbital as *mut ::core::ffi::c_void);
    free(orbital_targeted_orbital as *mut ::core::ffi::c_void);
    'port_c_scope_10564: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_11160: {
                free(*spe_targeted_orbital.offset(spe as isize) as *mut ::core::ffi::c_void);
            }
            spe += 1;
        }
    }
    free(spe_targeted_orbital as *mut ::core::ffi::c_void);
    free(CGlobals::dim_SRS as *mut ::core::ffi::c_void);
    'port_c_scope_10567: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_11017: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_11061: {
                        Bnum = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_11062: {
                        Bnum = 0 as ::core::ffi::c_int;
                        'port_c_scope_11064: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_11068: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    Bnum += *CGlobals::Spe_Total_NO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
                'port_c_scope_11020: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Bnum {
                        'port_c_scope_11035: {
                            free(*(*CGlobals::SRS.offset(Mc_AN as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*CGlobals::SRS.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(CGlobals::SRS as *mut ::core::ffi::c_void);
    'port_c_scope_10569: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_10788: {
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_10790: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF + CGlobals::MatomnumS {
                        'port_c_scope_10806: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_10938: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_10939: {
                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            'port_c_scope_10808: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_10827: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_10885: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_10886: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        'port_c_scope_10829: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_10852: {
                                                    free(
                                                        *(*(*(*CGlobals::RhoPA.offset(k as isize))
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
                                            *(*(*CGlobals::RhoPA.offset(k as isize))
                                                .offset(Mc_AN as isize))
                                            .offset(h_AN as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    h_AN += 1;
                                }
                            }
                            free(
                                *(*CGlobals::RhoPA.offset(k as isize)).offset(Mc_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        Mc_AN += 1;
                    }
                }
                free(*CGlobals::RhoPA.offset(k as isize) as *mut ::core::ffi::c_void);
            }
            k += 1;
        }
    }
    free(CGlobals::RhoPA as *mut ::core::ffi::c_void);
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_10572: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF + CGlobals::MatomnumS {
            'port_c_scope_10585: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_10713: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_10714: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                'port_c_scope_10587: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_10603: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_10656: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_10657: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_10605: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_10625: {
                                        free(
                                            *(*(*CGlobals::SPA.offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*CGlobals::SPA.offset(Mc_AN as isize)).offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*CGlobals::SPA.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(CGlobals::SPA as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Copy_OLP_DM() {
    let mut spin: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut tno2: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut size1: ::core::ffi::c_int = 0;
    let mut size2: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut Anum: ::core::ffi::c_int = 0;
    let mut NUM: ::core::ffi::c_int = 0;
    let mut Bnum: ::core::ffi::c_int = 0;
    let mut Gi: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut jan: ::core::ffi::c_int = 0;
    let mut jg: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut n2: ::core::ffi::c_int = 0;
    let mut ig: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_H_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Snd_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut Rcv_S_Size: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut tmp_array: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array2: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut sum: ::core::ffi::c_double = 0.;
    let mut S_DC: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Rho_DC: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut C: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut IDS: ::core::ffi::c_int = 0;
    let mut IDR: ::core::ffi::c_int = 0;
    let mut tag: ::core::ffi::c_int = 999 as ::core::ffi::c_int;
    let mut stat: MPI_Status = ompi_status_public_t {
        MPI_SOURCE: 0,
        MPI_TAG: 0,
        MPI_ERROR: 0,
        _cancelled: 0,
        _ucount: 0,
    };
    let mut request: MPI_Request = ::core::ptr::null_mut::<ompi_request_t>();
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Snd_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_H_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Snd_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    Rcv_S_Size = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(numprocs as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::RhoPA = malloc(
        (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_18123: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_21723: {
                let fresh20 = &raw mut *CGlobals::RhoPA.offset(k as isize);
                *fresh20 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (CGlobals::Matomnum
                                + CGlobals::MatomnumF
                                + CGlobals::MatomnumS
                                + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_21726: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF + CGlobals::MatomnumS {
                        'port_c_scope_21730: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21920: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21921: {
                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            let fresh21 = &raw mut *(*CGlobals::RhoPA.offset(k as isize))
                                .offset(Mc_AN as isize);
                            *fresh21 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_21733: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_21737: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_21841: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_21842: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh22 = &raw mut *(*(*CGlobals::RhoPA
                                            .offset(k as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh22 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_21740: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_21744: {
                                                    let fresh23 =
                                                        &raw mut *(*(*(*CGlobals::RhoPA
                                                            .offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize);
                                                    *fresh23 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_21746: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            *(*(*(*(*CGlobals::RhoPA
                                                                .offset(k as isize))
                                                            .offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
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
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    CGlobals::SPA = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t).wrapping_mul(
            (CGlobals::Matomnum
                + CGlobals::MatomnumF
                + CGlobals::MatomnumS
                + 1 as ::core::ffi::c_int) as size_t,
        ),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
    'port_c_scope_18126: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF + CGlobals::MatomnumS {
            'port_c_scope_21465: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_21639: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_21640: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                let fresh24 = &raw mut *CGlobals::SPA.offset(Mc_AN as isize);
                *fresh24 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_21468: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_21472: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_21564: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_21565: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            let fresh25 = &raw mut *(*CGlobals::SPA.offset(Mc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh25 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_21475: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_21479: {
                                        let fresh26 = &raw mut *(*(*CGlobals::SPA
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh26 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_21481: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                *(*(*(*CGlobals::SPA.offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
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
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_18127: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_21250: {
                'port_c_scope_21251: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_21255: {
                            Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                            'port_c_scope_21259: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_21263: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                        'port_c_scope_21267: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_21271: {
                                                    'port_c_scope_21272: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_21276: {
                                                                *(*(*(*(*CGlobals::RhoPA
                                                                    .offset(k as isize))
                                                                .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *(*(*(*(*(*CGlobals::DM
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(k as isize))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                                *(*(*(*CGlobals::SPA
                                                                    .offset(Mc_AN as isize))
                                                                .offset(h_AN as isize))
                                                                .offset(i as isize))
                                                                .offset(j as isize) =
                                                                    *(*(*(*(*CGlobals::OLP
                                                                        .offset(
                                                                            0 as ::core::ffi::c_int
                                                                                as isize,
                                                                        ))
                                                                    .offset(Mc_AN as isize))
                                                                    .offset(h_AN as isize))
                                                                    .offset(i as isize))
                                                                    .offset(j as isize);
                                                            }
                                                            j += 1;
                                                        }
                                                    }
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            k += 1;
        }
    }
    'port_c_scope_18128: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_20899: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_20904: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_21009: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_21020: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_21056: {
                                            'port_c_scope_21057: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_21061: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_21066: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_21070: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    size1 += tno1 * tno2;
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                *Snd_H_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_21010: {
                                *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_20951: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_H_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_20952: {
                                *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_20905: {
                        *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_18130: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_20293: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_20298: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_20601: {
                                size1 = *Snd_H_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_20605: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_20636: {
                                            'port_c_scope_20637: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_20641: {
                                                        Mc_AN = *(*CGlobals::Snd_MAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Gc_AN = *(*CGlobals::Snd_GAN
                                                            .offset(IDS as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_20646: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_20650: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_20654: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_20658: {
                                                                                'port_c_scope_20659: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_20663: {
                                                                                            *tmp_array.offset(num as isize) = *(*(*(*(*CGlobals::RhoPA
                                                                                                .offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize);
                                                                                            num +=
                                                                                                1;
                                                                                        }
                                                                                        j += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_20335: {
                                size2 = *Rcv_H_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_20340: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_20351: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_20353: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_20357: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_20362: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_20366: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_20370: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_20374: {
                                                                                'port_c_scope_20375: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_20379: {
                                                                                            *(*(*(*(*CGlobals::RhoPA.offset(spin as isize))
                                                                                                .offset(Mc_AN as isize))
                                                                                                .offset(h_AN as isize))
                                                                                                .offset(i as isize))
                                                                                                .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                            num +=
                                                                                                1;
                                                                                        }
                                                                                        j += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                }
                                                                h_AN += 1;
                                                            }
                                                        }
                                                    }
                                                    n += 1;
                                                }
                                            }
                                        }
                                        spin += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_20303: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                                free(tmp_array as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    'port_c_scope_18131: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19933: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_19938: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_20044: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_20055: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                        + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    {
                                        'port_c_scope_20091: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_20096: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_20100: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_20104: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_20108: {
                                                                    'port_c_scope_20109: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_20113: {
                                                                                size1 += 1;
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        n += 1;
                                    }
                                }
                                *Snd_S_Size.offset(IDS as isize) = size1;
                                MPI_Isend(
                                    &raw mut size1 as *const ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        } else {
                            'port_c_scope_20045: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19985: {
                                MPI_Recv(
                                    &raw mut size2 as *mut ::core::ffi::c_void,
                                    1 as ::core::ffi::c_int,
                                    &raw mut CGlobals::ompi_mpi_int as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                *Rcv_S_Size.offset(IDR as isize) = size2;
                            }
                        } else {
                            'port_c_scope_19986: {
                                *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            MPI_Wait(&raw mut request, &raw mut stat);
                        }
                    }
                } else {
                    'port_c_scope_19939: {
                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_18133: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_19328: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_19333: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19645: {
                                size1 = *Snd_S_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_19649: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                        + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    {
                                        'port_c_scope_19682: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_19687: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_19691: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_19695: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_19699: {
                                                                    'port_c_scope_19700: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_19704: {
                                                                                *tmp_array.offset(num as isize) = *(*(*(*CGlobals::SPA
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize);
                                                                                num += 1;
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        n += 1;
                                    }
                                }
                                MPI_Isend(
                                    tmp_array.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *const ::core::ffi::c_void,
                                    size1,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDS,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut request,
                                );
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19377: {
                                size2 = *Rcv_S_Size.offset(IDR as isize);
                                tmp_array2 = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size2 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                MPI_Recv(
                                    tmp_array2.offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double
                                        as *mut ::core::ffi::c_void,
                                    size2,
                                    &raw mut CGlobals::ompi_mpi_double as *mut ::core::ffi::c_void
                                        as MPI_Datatype,
                                    IDR,
                                    tag,
                                    CGlobals::mpi_comm_level1,
                                    &raw mut stat,
                                );
                                num = 0 as ::core::ffi::c_int;
                                Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                    - 1 as ::core::ffi::c_int;
                                'port_c_scope_19383: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                        + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    {
                                        'port_c_scope_19395: {
                                            Mc_AN += 1;
                                            Gc_AN = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_19400: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_19404: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_19408: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_19412: {
                                                                    'port_c_scope_19413: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_19417: {
                                                                                *(*(*(*CGlobals::SPA.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                    .offset(i as isize))
                                                                                    .offset(j as isize) = *tmp_array2.offset(num as isize);
                                                                                num += 1;
                                                                            }
                                                                            j += 1;
                                                                        }
                                                                    }
                                                                }
                                                                i += 1;
                                                            }
                                                        }
                                                    }
                                                    h_AN += 1;
                                                }
                                            }
                                        }
                                        n += 1;
                                    }
                                }
                                free(tmp_array2 as *mut ::core::ffi::c_void);
                            }
                        }
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_19338: {
                                MPI_Wait(&raw mut request, &raw mut stat);
                                free(tmp_array as *mut ::core::ffi::c_void);
                            }
                        }
                    }
                }
            }
            ID += 1;
        }
    }
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::dim_SRS = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_int;
    CGlobals::SRS = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_18137: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_19141: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_19203: {
                        Bnum = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_19204: {
                        Bnum = 0 as ::core::ffi::c_int;
                        'port_c_scope_19206: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_19210: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    Bnum += *CGlobals::Spe_Total_NO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
                let fresh27 = &raw mut *CGlobals::SRS.offset(Mc_AN as isize);
                *fresh27 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Bnum as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_19145: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Bnum {
                        'port_c_scope_19158: {
                            let fresh28 = &raw mut *(*CGlobals::SRS.offset(Mc_AN as isize))
                                .offset(i as isize);
                            *fresh28 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(Bnum as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                *CGlobals::dim_SRS.offset(Mc_AN as isize) = Bnum;
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_18138: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_18174: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                Anum = 1 as ::core::ffi::c_int;
                'port_c_scope_18178: {
                    i = 0 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_19047: {
                            *MP.offset(i as isize) = Anum;
                            Gi = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                            Anum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                        }
                        i += 1;
                    }
                }
                NUM = Anum - 1 as ::core::ffi::c_int;
                n2 = NUM + 3 as ::core::ffi::c_int;
                S_DC = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_18182: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_18996: {
                            let fresh29 = &raw mut *S_DC.offset(i as isize);
                            *fresh29 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                Rho_DC = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_18184: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_18957: {
                            let fresh30 = &raw mut *Rho_DC.offset(i as isize);
                            *fresh30 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                C = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n2 as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_18186: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_18918: {
                            let fresh31 = &raw mut *C.offset(i as isize);
                            *fresh31 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_18187: {
                    i = 0 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_18463: {
                            ig = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            ian = *CGlobals::Spe_Total_CNO
                                .offset(*CGlobals::WhatSpecies.offset(ig as isize) as isize);
                            Anum = *MP.offset(i as isize);
                            ih = *CGlobals::S_G2M.offset(ig as isize);
                            'port_c_scope_18468: {
                                j = 0 as ::core::ffi::c_int;
                                while j
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_18472: {
                                        kl = *(*(*CGlobals::RMI1.offset(Mc_AN as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        jg = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(j as isize);
                                        jan =
                                            *CGlobals::Spe_Total_CNO
                                                .offset(*CGlobals::WhatSpecies.offset(jg as isize)
                                                    as isize);
                                        Bnum = *MP.offset(j as isize);
                                        if 0 as ::core::ffi::c_int <= kl {
                                            'port_c_scope_18479: {
                                                if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_18551: {
                                                        'port_c_scope_18676: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_18680: {
                                                                    'port_c_scope_18681: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < jan {
                                                                            'port_c_scope_18685: {
                                                                                *(*S_DC.offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n)
                                                                                        as isize,
                                                                                ) =
                                                                                    *(*(*(*CGlobals::SPA
                                                                                        .offset(
                                                                                        ih as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        kl as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        m as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        n as isize,
                                                                                    );
                                                                                *(*Rho_DC.offset((Bnum + n) as isize))
                                                                                    .offset((Anum + m) as isize) = 2.0f64
                                                                                    * *(*(*(*(*CGlobals::RhoPA.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                    }
                                                } else {
                                                    'port_c_scope_18552: {
                                                        'port_c_scope_18553: {
                                                            m = 0 as ::core::ffi::c_int;
                                                            while m < ian {
                                                                'port_c_scope_18557: {
                                                                    'port_c_scope_18558: {
                                                                        n = 0 as ::core::ffi::c_int;
                                                                        while n < jan {
                                                                            'port_c_scope_18562: {
                                                                                *(*S_DC.offset(
                                                                                    (Anum + m)
                                                                                        as isize,
                                                                                ))
                                                                                .offset(
                                                                                    (Bnum + n)
                                                                                        as isize,
                                                                                ) =
                                                                                    *(*(*(*CGlobals::SPA
                                                                                        .offset(
                                                                                        ih as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        kl as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        m as isize,
                                                                                    ))
                                                                                    .offset(
                                                                                        n as isize,
                                                                                    );
                                                                                *(*Rho_DC.offset((Bnum + n) as isize))
                                                                                    .offset((Anum + m) as isize) = *(*(*(*(*CGlobals::RhoPA
                                                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(ih as isize))
                                                                                    .offset(kl as isize))
                                                                                    .offset(m as isize))
                                                                                    .offset(n as isize)
                                                                                    + *(*(*(*(*CGlobals::RhoPA.offset(1 as ::core::ffi::c_int as isize))
                                                                                        .offset(ih as isize))
                                                                                        .offset(kl as isize))
                                                                                        .offset(m as isize))
                                                                                        .offset(n as isize);
                                                                            }
                                                                            n += 1;
                                                                        }
                                                                    }
                                                                }
                                                                m += 1;
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        } else {
                                            'port_c_scope_18480: {
                                                'port_c_scope_18481: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < ian {
                                                        'port_c_scope_18485: {
                                                            'port_c_scope_18486: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < jan {
                                                                    'port_c_scope_18490: {
                                                                        *(*S_DC.offset((Anum + m) as isize))
                                                                            .offset((Bnum + n) as isize) = 0.0f64;
                                                                        *(*Rho_DC.offset((Bnum + n) as isize))
                                                                            .offset((Anum + m) as isize) = 0.0f64;
                                                                    }
                                                                    n += 1;
                                                                }
                                                            }
                                                        }
                                                        m += 1;
                                                    }
                                                }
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
                'port_c_scope_18188: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= NUM {
                        'port_c_scope_18384: {
                            'port_c_scope_18385: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= NUM {
                                    'port_c_scope_18389: {
                                        sum = 0.0f64;
                                        'port_c_scope_18391: {
                                            k = 1 as ::core::ffi::c_int;
                                            while k <= NUM {
                                                'port_c_scope_18408: {
                                                    sum += *(*S_DC.offset(i as isize))
                                                        .offset(k as isize)
                                                        * *(*Rho_DC.offset(j as isize))
                                                            .offset(k as isize);
                                                }
                                                k += 1;
                                            }
                                        }
                                        *(*C.offset(i as isize)).offset(j as isize) = sum;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_18189: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= *CGlobals::dim_SRS.offset(Mc_AN as isize) {
                        'port_c_scope_18284: {
                            'port_c_scope_18285: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= *CGlobals::dim_SRS.offset(Mc_AN as isize) {
                                    'port_c_scope_18289: {
                                        sum = 0.0f64;
                                        'port_c_scope_18291: {
                                            k = 1 as ::core::ffi::c_int;
                                            while k <= NUM {
                                                'port_c_scope_18319: {
                                                    sum += *(*C.offset(i as isize))
                                                        .offset(k as isize)
                                                        * *(*S_DC.offset(j as isize))
                                                            .offset(k as isize);
                                                }
                                                k += 1;
                                            }
                                        }
                                        *(*(*CGlobals::SRS.offset(Mc_AN as isize))
                                            .offset((i - 1 as ::core::ffi::c_int) as isize))
                                        .offset((j - 1 as ::core::ffi::c_int) as isize) = sum;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                'port_c_scope_18190: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_18261: {
                            free(*S_DC.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(S_DC as *mut ::core::ffi::c_void);
                'port_c_scope_18192: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_18230: {
                            free(*Rho_DC.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                'port_c_scope_18193: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_18205: {
                            free(*C.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(C as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(Snd_H_Size as *mut ::core::ffi::c_void);
    free(Rcv_H_Size as *mut ::core::ffi::c_void);
    free(Snd_S_Size as *mut ::core::ffi::c_void);
    free(Rcv_S_Size as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Opt_Object_Function(
    mut Nto: ::core::ffi::c_int,
    mut atom_targeted_orbital: *mut ::core::ffi::c_int,
    mut orbital_targeted_orbital: *mut ::core::ffi::c_int,
    mut spe_targeted_orbital: *mut *mut ::core::ffi::c_int,
    mut Num_vOrbs: *mut ::core::ffi::c_int,
) {
    let mut dim: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut gamma: ::core::ffi::c_int = 0;
    let mut step: ::core::ffi::c_int = 0;
    let mut ian: ::core::ffi::c_int = 0;
    let mut ih: ::core::ffi::c_int = 0;
    let mut kl: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut lA1: ::core::ffi::c_int = 0;
    let mut lA2: ::core::ffi::c_int = 0;
    let mut lA3: ::core::ffi::c_int = 0;
    let mut RA: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut hA_AN: ::core::ffi::c_int = 0;
    let mut lD1: ::core::ffi::c_int = 0;
    let mut lD2: ::core::ffi::c_int = 0;
    let mut lD3: ::core::ffi::c_int = 0;
    let mut RD: ::core::ffi::c_int = 0;
    let mut MC_AN: ::core::ffi::c_int = 0;
    let mut lC1: ::core::ffi::c_int = 0;
    let mut lC2: ::core::ffi::c_int = 0;
    let mut lC3: ::core::ffi::c_int = 0;
    let mut RC: ::core::ffi::c_int = 0;
    let mut GC_AN: ::core::ffi::c_int = 0;
    let mut GD_AN: ::core::ffi::c_int = 0;
    let mut hD_AN: ::core::ffi::c_int = 0;
    let mut hC_AN: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut lB1: ::core::ffi::c_int = 0;
    let mut lB2: ::core::ffi::c_int = 0;
    let mut lB3: ::core::ffi::c_int = 0;
    let mut hB_AN: ::core::ffi::c_int = 0;
    let mut RB: ::core::ffi::c_int = 0;
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut RMI3: *mut *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_int>();
    let mut acoes: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut gra: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut overlap_wanniers: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut occupation: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut similarity: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut bb: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut *mut *mut ::core::ffi::c_double>();
    let mut norm: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    dim = 1 as ::core::ffi::c_int;
    'port_c_scope_11271: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_18037: {
                *MP.offset(i as isize) = dim;
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                dim += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    dim = dim - 1 as ::core::ffi::c_int;
    acoes = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_11274: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17785: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_17959: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_17960: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                let fresh3 = &raw mut *acoes.offset(Mc_AN as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_17788: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_17792: {
                            let fresh4 =
                                &raw mut *(*acoes.offset(Mc_AN as isize)).offset(h_AN as isize);
                            *fresh4 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_17865: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_17866: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_17795: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_17799: {
                                        let fresh5 = &raw mut *(*(*acoes.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh5 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_17801: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                *(*(*(*acoes.offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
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
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    gra = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_11276: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17539: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_17713: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_17714: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                let fresh6 = &raw mut *gra.offset(Mc_AN as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_17542: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_17546: {
                            let fresh7 =
                                &raw mut *(*gra.offset(Mc_AN as isize)).offset(h_AN as isize);
                            *fresh7 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_17619: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_17620: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_17549: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_17553: {
                                        let fresh8 = &raw mut *(*(*gra.offset(Mc_AN as isize))
                                            .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh8 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_17555: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                *(*(*(*gra.offset(Mc_AN as isize))
                                                    .offset(h_AN as isize))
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
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    occupation = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11278: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17424: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_17467: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_17468: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                let fresh9 = &raw mut *occupation.offset(Mc_AN as isize);
                *fresh9 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(tno0 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_17427: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tno0 {
                        *(*occupation.offset(Mc_AN as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    similarity = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_11280: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17309: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_17352: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_17353: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                let fresh10 = &raw mut *similarity.offset(Mc_AN as isize);
                *fresh10 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(tno0 as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_17312: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tno0 {
                        *(*similarity.offset(Mc_AN as isize)).offset(i as isize) = 0.0f64;
                        i += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    overlap_wanniers = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_11282: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_17071: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_17230: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        *CGlobals::SNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_17231: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                let fresh11 = &raw mut *overlap_wanniers.offset(Mc_AN as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize)
                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                                + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_17074: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN
                        < *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                            + 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_17078: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_17138: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_17139: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *Num_vOrbs.offset(Hwan as isize);
                                }
                            }
                            let fresh12 = &raw mut *(*overlap_wanniers.offset(Mc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh12 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_17081: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_17085: {
                                        let fresh13 = &raw mut *(*(*overlap_wanniers
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh13 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    bb = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_double;
    'port_c_scope_11284: {
        h_AN = 0 as ::core::ffi::c_int;
        while h_AN < CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] {
            'port_c_scope_16941: {
                let fresh14 = &raw mut *bb.offset(h_AN as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_16943: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_16947: {
                            let fresh15 = &raw mut *(*bb.offset(h_AN as isize)).offset(i as isize);
                            *fresh15 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_16949: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_16953: {
                                        let fresh16 = &raw mut *(*(*bb.offset(h_AN as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        *fresh16 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(
                                                    CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize]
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
            }
            h_AN += 1;
        }
    }
    RMI3 = malloc(
        (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul((CGlobals::Matomnum + 1 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_11286: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_16774: {
                let fresh17 = &raw mut *RMI3.offset(Mc_AN as isize);
                *fresh17 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(
                            CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_int;
                'port_c_scope_16776: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] {
                        'port_c_scope_16780: {
                            let fresh18 =
                                &raw mut *(*RMI3.offset(Mc_AN as isize)).offset(i as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            )
                                as *mut *mut ::core::ffi::c_int;
                            'port_c_scope_16782: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_16786: {
                                        let fresh19 = &raw mut *(*(*RMI3.offset(Mc_AN as isize))
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        *fresh19 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_int>()
                                                as size_t)
                                                .wrapping_mul(
                                                    CGlobals::List_YOUSO
                                                        [8 as ::core::ffi::c_int as usize]
                                                        as size_t,
                                                ),
                                        )
                                            as *mut ::core::ffi::c_int;
                                        'port_c_scope_16788: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < CGlobals::List_YOUSO
                                                [8 as ::core::ffi::c_int as usize]
                                            {
                                                *(*(*(*RMI3.offset(Mc_AN as isize))
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize) = -(1 as ::core::ffi::c_int);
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
            Mc_AN += 1;
        }
    }
    'port_c_scope_11287: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_16311: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                'port_c_scope_16313: {
                    hA_AN = 0 as ::core::ffi::c_int;
                    while hA_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_16317: {
                            GA_AN =
                                *(*CGlobals::natn.offset(Gc_AN as isize)).offset(hA_AN as isize);
                            RA = *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(hA_AN as isize);
                            lA1 = *(*CGlobals::atv_ijk.offset(RA as isize))
                                .offset(1 as ::core::ffi::c_int as isize);
                            lA2 = *(*CGlobals::atv_ijk.offset(RA as isize))
                                .offset(2 as ::core::ffi::c_int as isize);
                            lA3 = *(*CGlobals::atv_ijk.offset(RA as isize))
                                .offset(3 as ::core::ffi::c_int as isize);
                            'port_c_scope_16323: {
                                hB_AN = 0 as ::core::ffi::c_int;
                                while hB_AN
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_16327: {
                                        GB_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(hB_AN as isize);
                                        RB = *(*CGlobals::ncn.offset(Gc_AN as isize))
                                            .offset(hB_AN as isize);
                                        lB1 = *(*CGlobals::atv_ijk.offset(RB as isize))
                                            .offset(1 as ::core::ffi::c_int as isize);
                                        lB2 = *(*CGlobals::atv_ijk.offset(RB as isize))
                                            .offset(2 as ::core::ffi::c_int as isize);
                                        lB3 = *(*CGlobals::atv_ijk.offset(RB as isize))
                                            .offset(3 as ::core::ffi::c_int as isize);
                                        'port_c_scope_16333: {
                                            hC_AN = 0 as ::core::ffi::c_int;
                                            while hC_AN <= *CGlobals::FNAN.offset(GB_AN as isize) {
                                                'port_c_scope_16337: {
                                                    GC_AN = *(*CGlobals::natn
                                                        .offset(GB_AN as isize))
                                                    .offset(hC_AN as isize);
                                                    RC = *(*CGlobals::ncn.offset(GB_AN as isize))
                                                        .offset(hC_AN as isize);
                                                    MC_AN = *CGlobals::S_G2M.offset(GC_AN as isize);
                                                    lC1 =
                                                        lB1 + *(*CGlobals::atv_ijk
                                                            .offset(RC as isize))
                                                        .offset(1 as ::core::ffi::c_int as isize);
                                                    lC2 =
                                                        lB2 + *(*CGlobals::atv_ijk
                                                            .offset(RC as isize))
                                                        .offset(2 as ::core::ffi::c_int as isize);
                                                    lC3 =
                                                        lB3 + *(*CGlobals::atv_ijk
                                                            .offset(RC as isize))
                                                        .offset(3 as ::core::ffi::c_int as isize);
                                                    if MC_AN != -(1 as ::core::ffi::c_int) {
                                                        'port_c_scope_16346: {
                                                            po = 0 as ::core::ffi::c_int;
                                                            'port_c_scope_16348: {
                                                                hD_AN = 0 as ::core::ffi::c_int;
                                                                while hD_AN
                                                                    <= *CGlobals::FNAN
                                                                        .offset(GA_AN as isize)
                                                                {
                                                                    GD_AN = *(*CGlobals::natn
                                                                        .offset(GA_AN as isize))
                                                                    .offset(hD_AN as isize);
                                                                    RD = *(*CGlobals::ncn
                                                                        .offset(GA_AN as isize))
                                                                    .offset(hD_AN as isize);
                                                                    lD1 = lA1
                                                                        + *(*CGlobals::atv_ijk
                                                                            .offset(RD as isize))
                                                                        .offset(
                                                                            1 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                    lD2 = lA2
                                                                        + *(*CGlobals::atv_ijk
                                                                            .offset(RD as isize))
                                                                        .offset(
                                                                            2 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                    lD3 = lA3
                                                                        + *(*CGlobals::atv_ijk
                                                                            .offset(RD as isize))
                                                                        .offset(
                                                                            3 as ::core::ffi::c_int
                                                                                as isize,
                                                                        );
                                                                    if lC1 == lD1
                                                                        && lC2 == lD2
                                                                        && lC3 == lD3
                                                                        && GC_AN == GD_AN
                                                                    {
                                                                        'port_c_scope_16367: {
                                                                            *(*(*(*RMI3.offset(Mc_AN as isize)).offset(hA_AN as isize))
                                                                                .offset(hB_AN as isize))
                                                                                .offset(hC_AN as isize) = hD_AN;
                                                                            po = 1 as ::core::ffi::c_int;
                                                                        }
                                                                    }
                                                                    if po == 1 as ::core::ffi::c_int
                                                                    {
                                                                        break;
                                                                    }
                                                                    hD_AN += 1;
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                hC_AN += 1;
                                            }
                                        }
                                    }
                                    hB_AN += 1;
                                }
                            }
                        }
                        hA_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_11288: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_16227: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno0 = *Num_vOrbs.offset(Cwan as isize);
                'port_c_scope_16231: {
                    i = 0 as ::core::ffi::c_int;
                    while i < tno0 {
                        'port_c_scope_16235: {
                            j = *(*spe_targeted_orbital.offset(Cwan as isize)).offset(i as isize);
                            *(*(*(*acoes.offset(Mc_AN as isize))
                                .offset(0 as ::core::ffi::c_int as isize))
                            .offset(i as isize))
                            .offset(j as isize) = 1.0f64;
                        }
                        i += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_11289: {
        step = 1 as ::core::ffi::c_int;
        while step < 2000 as ::core::ffi::c_int {
            'port_c_scope_12388: {
                Calc_Gradient(
                    step,
                    dim,
                    Nto,
                    RMI3,
                    acoes,
                    gra,
                    occupation,
                    similarity,
                    overlap_wanniers,
                    bb,
                    MP,
                    atom_targeted_orbital,
                    orbital_targeted_orbital,
                    spe_targeted_orbital,
                    Num_vOrbs,
                );
                'port_c_scope_12390: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_12394: {
                            Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *Num_vOrbs.offset(Cwan as isize);
                            'port_c_scope_12398: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_12402: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                        'port_c_scope_12406: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_12410: {
                                                    'port_c_scope_12411: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_12415: {
                                                                if step < 100 as ::core::ffi::c_int
                                                                {
                                                                    *(*(*(*acoes.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = *(*(*(*acoes.offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize)
                                                                        - 0.0004f64
                                                                            * *(*(*(*gra.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
                                                                } else {
                                                                    *(*(*(*acoes.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize) = *(*(*(*acoes.offset(Mc_AN as isize))
                                                                        .offset(h_AN as isize))
                                                                        .offset(i as isize))
                                                                        .offset(j as isize)
                                                                        - 0.0010f64
                                                                            * *(*(*(*gra.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                                                .offset(i as isize))
                                                                                .offset(j as isize);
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
                                    h_AN += 1;
                                }
                            }
                        }
                        Mc_AN += 1;
                    }
                }
            }
            step += 1;
        }
    }
    sum = 0.0f64;
    'port_c_scope_11291: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_12294: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_12297: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *Num_vOrbs.offset(Cwan as isize) {
                        'port_c_scope_12301: {
                            printf(
                                b"Mc_AN=%2d i=%2d occupation=%15.12f similarity=%15.12f\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                                Mc_AN,
                                i,
                                *(*occupation.offset(Mc_AN as isize)).offset(i as isize),
                                *(*similarity.offset(Mc_AN as isize)).offset(i as isize),
                            );
                            sum += *(*occupation.offset(Mc_AN as isize)).offset(i as isize);
                        }
                        i += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    printf(
        b"Sum of occupations = %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        sum,
    );
    printf(b"overlap_wanniers\n\0" as *const u8 as *const ::core::ffi::c_char);
    'port_c_scope_11294: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_12119: {
                let mut mu: ::core::ffi::c_int = 0;
                let mut nu: ::core::ffi::c_int = 0;
                let mut wanB: ::core::ffi::c_int = 0;
                let mut tnoB: ::core::ffi::c_int = 0;
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_12123: {
                    mu = 0 as ::core::ffi::c_int;
                    while mu < *Num_vOrbs.offset(Cwan as isize) {
                        'port_c_scope_12127: {
                            'port_c_scope_12128: {
                                hB_AN = 0 as ::core::ffi::c_int;
                                while hB_AN
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_12140: {
                                        GB_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(hB_AN as isize);
                                        wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                        tnoB = *CGlobals::Spe_Total_NO.offset(wanB as isize);
                                        'port_c_scope_12144: {
                                            nu = 0 as ::core::ffi::c_int;
                                            while nu < *Num_vOrbs.offset(wanB as isize) {
                                                'port_c_scope_12148: {
                                                    printf(
                                                        b"%6.4f \0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        *(*(*(*overlap_wanniers
                                                            .offset(Mc_AN as isize))
                                                        .offset(hB_AN as isize))
                                                        .offset(mu as isize))
                                                        .offset(nu as isize),
                                                    );
                                                }
                                                nu += 1;
                                            }
                                        }
                                    }
                                    hB_AN += 1;
                                }
                            }
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                        mu += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_11295: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_12027: {
                'port_c_scope_12028: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] {
                        'port_c_scope_12043: {
                            'port_c_scope_12044: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_12063: {
                                        free(
                                            *(*(*RMI3.offset(Mc_AN as isize)).offset(i as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*(*RMI3.offset(Mc_AN as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*RMI3.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(RMI3 as *mut ::core::ffi::c_void);
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_11298: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_11834: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_11954: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_11955: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                'port_c_scope_11836: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_11851: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_11901: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_11902: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_11853: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_11872: {
                                        free(
                                            *(*(*acoes.offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(*(*acoes.offset(Mc_AN as isize)).offset(h_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        h_AN += 1;
                    }
                }
                free(*acoes.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(acoes as *mut ::core::ffi::c_void);
    'port_c_scope_11300: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_11646: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_11769: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_11770: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                'port_c_scope_11648: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_11663: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_11713: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_11714: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            'port_c_scope_11665: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_11684: {
                                        free(
                                            *(*(*gra.offset(Mc_AN as isize)).offset(h_AN as isize))
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(*(*gra.offset(Mc_AN as isize)).offset(h_AN as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        h_AN += 1;
                    }
                }
                free(*gra.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(gra as *mut ::core::ffi::c_void);
    'port_c_scope_11302: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_11616: {
                free(*occupation.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(occupation as *mut ::core::ffi::c_void);
    'port_c_scope_11304: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_11586: {
                free(*similarity.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(similarity as *mut ::core::ffi::c_void);
    'port_c_scope_11306: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_11422: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_11513: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                        *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                        *CGlobals::SNAN.offset(0 as ::core::ffi::c_int as isize) =
                            0 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_11514: {
                        Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *Num_vOrbs.offset(Cwan as isize);
                    }
                }
                'port_c_scope_11424: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN
                        < *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                            + 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_11440: {
                            'port_c_scope_11441: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_11460: {
                                        free(
                                            *(*(*overlap_wanniers.offset(Mc_AN as isize))
                                                .offset(h_AN as isize))
                                            .offset(i as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            free(
                                *(*overlap_wanniers.offset(Mc_AN as isize)).offset(h_AN as isize)
                                    as *mut ::core::ffi::c_void,
                            );
                        }
                        h_AN += 1;
                    }
                }
                free(*overlap_wanniers.offset(Mc_AN as isize) as *mut ::core::ffi::c_void);
            }
            Mc_AN += 1;
        }
    }
    free(overlap_wanniers as *mut ::core::ffi::c_void);
    'port_c_scope_11308: {
        h_AN = 0 as ::core::ffi::c_int;
        while h_AN < CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize] {
            'port_c_scope_11320: {
                'port_c_scope_11321: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                        'port_c_scope_11337: {
                            'port_c_scope_11338: {
                                j = 0 as ::core::ffi::c_int;
                                while j < CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] {
                                    'port_c_scope_11358: {
                                        free(
                                            *(*(*bb.offset(h_AN as isize)).offset(i as isize))
                                                .offset(j as isize)
                                                as *mut ::core::ffi::c_void,
                                        );
                                    }
                                    j += 1;
                                }
                            }
                            free(*(*bb.offset(h_AN as isize)).offset(i as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(*bb.offset(h_AN as isize) as *mut ::core::ffi::c_void);
            }
            h_AN += 1;
        }
    }
    free(bb as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_Gradient(
    mut step: ::core::ffi::c_int,
    mut dim: ::core::ffi::c_int,
    mut Nto: ::core::ffi::c_int,
    mut RMI3: *mut *mut *mut *mut ::core::ffi::c_int,
    mut acoes: *mut *mut *mut *mut ::core::ffi::c_double,
    mut gra: *mut *mut *mut *mut ::core::ffi::c_double,
    mut occupation: *mut *mut ::core::ffi::c_double,
    mut similarity: *mut *mut ::core::ffi::c_double,
    mut overlap_wanniers: *mut *mut *mut *mut ::core::ffi::c_double,
    mut bb: *mut *mut *mut *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut atom_targeted_orbital: *mut ::core::ffi::c_int,
    mut orbital_targeted_orbital: *mut ::core::ffi::c_int,
    mut spe_targeted_orbital: *mut *mut ::core::ffi::c_int,
    mut Num_vOrbs: *mut ::core::ffi::c_int,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut ta: ::core::ffi::c_int = 0;
    let mut to: ::core::ffi::c_int = 0;
    let mut gamma: ::core::ffi::c_int = 0;
    let mut mu: ::core::ffi::c_int = 0;
    let mut nu: ::core::ffi::c_int = 0;
    let mut TGc_AN: ::core::ffi::c_int = 0;
    let mut TOrb: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut wanB: ::core::ffi::c_int = 0;
    let mut GA_AN: ::core::ffi::c_int = 0;
    let mut GB_AN: ::core::ffi::c_int = 0;
    let mut h_AN: ::core::ffi::c_int = 0;
    let mut MA_AN: ::core::ffi::c_int = 0;
    let mut tnoA: ::core::ffi::c_int = 0;
    let mut tnoB: ::core::ffi::c_int = 0;
    let mut iA: ::core::ffi::c_int = 0;
    let mut jB: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut orb: ::core::ffi::c_int = 0;
    let mut orbi: ::core::ffi::c_int = 0;
    let mut Gh_AN: ::core::ffi::c_int = 0;
    let mut tno1: ::core::ffi::c_int = 0;
    let mut Hwan: ::core::ffi::c_int = 0;
    let mut Cwan: ::core::ffi::c_int = 0;
    let mut tno0: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut hA_AN: ::core::ffi::c_int = 0;
    let mut hB_AN: ::core::ffi::c_int = 0;
    let mut MC_AN: ::core::ffi::c_int = 0;
    let mut wanC: ::core::ffi::c_int = 0;
    let mut tnoC: ::core::ffi::c_int = 0;
    let mut kAC: ::core::ffi::c_int = 0;
    let mut kBC: ::core::ffi::c_int = 0;
    let mut orb1: ::core::ffi::c_int = 0;
    let mut orb2: ::core::ffi::c_int = 0;
    let mut MB_AN: ::core::ffi::c_int = 0;
    let mut RB: ::core::ffi::c_int = 0;
    let mut hC_AN: ::core::ffi::c_int = 0;
    let mut GC_AN: ::core::ffi::c_int = 0;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum3: ::core::ffi::c_double = 0.;
    let mut F1: ::core::ffi::c_double = 0.;
    let mut F2: ::core::ffi::c_double = 0.;
    let mut F3: ::core::ffi::c_double = 0.;
    let mut norm: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut factor1: ::core::ffi::c_double = 0.;
    let mut factor2: ::core::ffi::c_double = 0.;
    let mut factor3: ::core::ffi::c_double = 0.;
    let mut LMP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    factor1 = 0.2f64;
    factor2 = 0.2f64;
    factor3 = 100.0f64;
    'port_c_scope_12699: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_16041: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno0 = *Num_vOrbs.offset(Cwan as isize);
                'port_c_scope_16045: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_16049: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                            'port_c_scope_16053: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_16057: {
                                        'port_c_scope_16058: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_16062: {
                                                    *(*(*(*gra.offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i as isize))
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
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    LMP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[2 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    F1 = 0.0f64;
    'port_c_scope_12702: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_15609: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_15613: {
                    hA_AN = 0 as ::core::ffi::c_int;
                    while hA_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_15934: {
                            GA_AN =
                                *(*CGlobals::natn.offset(Gc_AN as isize)).offset(hA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            tnoA = *CGlobals::Spe_Total_NO.offset(wanA as isize);
                            *LMP.offset(hA_AN as isize) = num;
                            num += tnoA;
                        }
                        hA_AN += 1;
                    }
                }
                'port_c_scope_15614: {
                    orb = 0 as ::core::ffi::c_int;
                    while orb < *Num_vOrbs.offset(Cwan as isize) {
                        'port_c_scope_15618: {
                            sum1 = 0.0f64;
                            'port_c_scope_15620: {
                                hA_AN = 0 as ::core::ffi::c_int;
                                while hA_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_15646: {
                                        GA_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(hA_AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_NO.offset(wanA as isize);
                                        iA = *LMP.offset(hA_AN as isize);
                                        'port_c_scope_15651: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_15655: {
                                                    sum2 = 0.0f64;
                                                    'port_c_scope_15657: {
                                                        hB_AN = 0 as ::core::ffi::c_int;
                                                        while hB_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_15686: {
                                                                GB_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(hB_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(GB_AN as isize);
                                                                tnoB = *CGlobals::Spe_Total_NO
                                                                    .offset(wanB as isize);
                                                                jB = *LMP.offset(hB_AN as isize);
                                                                'port_c_scope_15691: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_15695: {
                                                                            sum1
                                                                                += *(*(*(*acoes.offset(Mc_AN as isize))
                                                                                    .offset(hA_AN as isize))
                                                                                    .offset(orb as isize))
                                                                                    .offset(i as isize)
                                                                                    * *(*(*(*acoes.offset(Mc_AN as isize))
                                                                                        .offset(hB_AN as isize))
                                                                                        .offset(orb as isize))
                                                                                        .offset(j as isize)
                                                                                    * *(*(*CGlobals::SRS.offset(Mc_AN as isize))
                                                                                        .offset((iA + i) as isize))
                                                                                        .offset((jB + j) as isize);
                                                                            sum2
                                                                                += *(*(*(*acoes.offset(Mc_AN as isize))
                                                                                    .offset(hB_AN as isize))
                                                                                    .offset(orb as isize))
                                                                                    .offset(j as isize)
                                                                                    * *(*(*CGlobals::SRS.offset(Mc_AN as isize))
                                                                                        .offset((iA + i) as isize))
                                                                                        .offset((jB + j) as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            hB_AN += 1;
                                                        }
                                                    }
                                                    *(*(*(*gra.offset(Mc_AN as isize))
                                                        .offset(hA_AN as isize))
                                                    .offset(orb as isize))
                                                    .offset(i as isize) = -factor1 * sum2;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    hA_AN += 1;
                                }
                            }
                            *(*occupation.offset(Mc_AN as isize)).offset(orb as isize) = sum1;
                            F1 -= factor1 * sum1;
                        }
                        orb += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    norm = 0.0f64;
    'port_c_scope_12704: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_15453: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno0 = *Num_vOrbs.offset(Cwan as isize);
                'port_c_scope_15457: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_15461: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                            'port_c_scope_15465: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_15469: {
                                        'port_c_scope_15470: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_15474: {
                                                    norm += *(*(*(*gra.offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        * *(*(*(*gra.offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    F2 = 0.0f64;
    'port_c_scope_12706: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_15063: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_15066: {
                    orb = 0 as ::core::ffi::c_int;
                    while orb < *Num_vOrbs.offset(Cwan as isize) {
                        'port_c_scope_15070: {
                            orbi =
                                *(*spe_targeted_orbital.offset(Cwan as isize)).offset(orb as isize);
                            sum1 = 0.0f64;
                            'port_c_scope_15073: {
                                hA_AN = 0 as ::core::ffi::c_int;
                                while hA_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_15100: {
                                        GA_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(hA_AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        tnoA = *CGlobals::Spe_Total_NO.offset(wanA as isize);
                                        'port_c_scope_15104: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tnoA {
                                                'port_c_scope_15108: {
                                                    sum2 = 0.0f64;
                                                    'port_c_scope_15110: {
                                                        hB_AN = 0 as ::core::ffi::c_int;
                                                        while hB_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(Gc_AN as isize)
                                                        {
                                                            'port_c_scope_15138: {
                                                                GB_AN = *(*CGlobals::natn
                                                                    .offset(Gc_AN as isize))
                                                                .offset(hB_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(GB_AN as isize);
                                                                tnoB = *CGlobals::Spe_Total_NO
                                                                    .offset(wanB as isize);
                                                                'port_c_scope_15142: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j < tnoB {
                                                                        'port_c_scope_15146: {
                                                                            sum1
                                                                                += *(*(*(*acoes.offset(Mc_AN as isize))
                                                                                    .offset(hA_AN as isize))
                                                                                    .offset(orb as isize))
                                                                                    .offset(i as isize)
                                                                                    * *(*(*(*acoes.offset(Mc_AN as isize))
                                                                                        .offset(hB_AN as isize))
                                                                                        .offset(orb as isize))
                                                                                        .offset(j as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(hA_AN as isize))
                                                                                        .offset(orbi as isize))
                                                                                        .offset(i as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(hB_AN as isize))
                                                                                        .offset(orbi as isize))
                                                                                        .offset(j as isize);
                                                                            sum2
                                                                                += *(*(*(*acoes.offset(Mc_AN as isize))
                                                                                    .offset(hB_AN as isize))
                                                                                    .offset(orb as isize))
                                                                                    .offset(j as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(hA_AN as isize))
                                                                                        .offset(orbi as isize))
                                                                                        .offset(i as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(Mc_AN as isize))
                                                                                        .offset(hB_AN as isize))
                                                                                        .offset(orbi as isize))
                                                                                        .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            hB_AN += 1;
                                                        }
                                                    }
                                                    *(*(*(*gra.offset(Mc_AN as isize))
                                                        .offset(hA_AN as isize))
                                                    .offset(orb as isize))
                                                    .offset(i as isize) -= factor2 * sum2;
                                                }
                                                i += 1;
                                            }
                                        }
                                    }
                                    hA_AN += 1;
                                }
                            }
                            *(*similarity.offset(Mc_AN as isize)).offset(orb as isize) = sum1;
                            F2 -= factor2 * sum1;
                        }
                        orb += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    norm = 0.0f64;
    'port_c_scope_12708: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_14907: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno0 = *Num_vOrbs.offset(Cwan as isize);
                'port_c_scope_14911: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_14915: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                            'port_c_scope_14919: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_14923: {
                                        'port_c_scope_14924: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_14928: {
                                                    norm += *(*(*(*gra.offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        * *(*(*(*gra.offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_12709: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_14767: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_14770: {
                    hB_AN = 0 as ::core::ffi::c_int;
                    while hB_AN
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_14774: {
                            GB_AN =
                                *(*CGlobals::natn.offset(Gc_AN as isize)).offset(hB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_NO.offset(wanB as isize);
                            'port_c_scope_14778: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < *Num_vOrbs.offset(Cwan as isize) {
                                    'port_c_scope_14782: {
                                        'port_c_scope_14783: {
                                            nu = 0 as ::core::ffi::c_int;
                                            while nu < *Num_vOrbs.offset(wanB as isize) {
                                                'port_c_scope_14787: {
                                                    *(*(*(*overlap_wanniers
                                                        .offset(Mc_AN as isize))
                                                    .offset(hB_AN as isize))
                                                    .offset(mu as isize))
                                                    .offset(nu as isize) = 0.0f64;
                                                }
                                                nu += 1;
                                            }
                                        }
                                    }
                                    mu += 1;
                                }
                            }
                        }
                        hB_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    'port_c_scope_13142: {
        'port_c_scope_13143: {
            Mc_AN = 1 as ::core::ffi::c_int;
            while Mc_AN <= CGlobals::Matomnum {
                'port_c_scope_13147: {
                    Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                    'port_c_scope_13150: {
                        hB_AN = 0 as ::core::ffi::c_int;
                        while hB_AN
                            <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                + *CGlobals::SNAN.offset(Gc_AN as isize)
                        {
                            'port_c_scope_13154: {
                                RB =
                                    *(*CGlobals::ncn.offset(Gc_AN as isize)).offset(hB_AN as isize);
                                GB_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                    .offset(hB_AN as isize);
                                MB_AN = *CGlobals::S_G2M.offset(GB_AN as isize);
                                wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                                'port_c_scope_13159: {
                                    h_AN = 0 as ::core::ffi::c_int;
                                    while h_AN
                                        < CGlobals::List_YOUSO[8 as ::core::ffi::c_int as usize]
                                    {
                                        'port_c_scope_13732: {
                                            'port_c_scope_13733: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < CGlobals::List_YOUSO
                                                    [7 as ::core::ffi::c_int as usize]
                                                {
                                                    'port_c_scope_13737: {
                                                        'port_c_scope_13738: {
                                                            j = 0 as ::core::ffi::c_int;
                                                            while j < CGlobals::List_YOUSO
                                                                [7 as ::core::ffi::c_int as usize]
                                                            {
                                                                'port_c_scope_13742: {
                                                                    'port_c_scope_13743: {
                                                                        k = 0 as ::core::ffi::c_int;
                                                                        while k < CGlobals::List_YOUSO[7
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        {
                                                                            'port_c_scope_13747: {
                                                                                *(*(*(*bb.offset(h_AN as isize)).offset(i as isize))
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
                                        }
                                        h_AN += 1;
                                    }
                                }
                                'port_c_scope_13160: {
                                    hA_AN = 0 as ::core::ffi::c_int;
                                    while hA_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_13412: {
                                            GA_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(hA_AN as isize);
                                            MA_AN = *CGlobals::S_G2M.offset(GA_AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_NO.offset(wanA as isize);
                                            'port_c_scope_13417: {
                                                hC_AN = 0 as ::core::ffi::c_int;
                                                while hC_AN
                                                    <= *CGlobals::FNAN.offset(GB_AN as isize)
                                                {
                                                    'port_c_scope_13421: {
                                                        GC_AN = *(*CGlobals::natn
                                                            .offset(GB_AN as isize))
                                                        .offset(hC_AN as isize);
                                                        MC_AN =
                                                            *CGlobals::S_G2M.offset(GC_AN as isize);
                                                        if MC_AN != -(1 as ::core::ffi::c_int) {
                                                            'port_c_scope_13426: {
                                                                wanC = *CGlobals::WhatSpecies
                                                                    .offset(GC_AN as isize);
                                                                tnoC = *CGlobals::Spe_Total_NO
                                                                    .offset(wanC as isize);
                                                                kAC = *(*(*(*RMI3
                                                                    .offset(Mc_AN as isize))
                                                                .offset(hA_AN as isize))
                                                                .offset(hB_AN as isize))
                                                                .offset(hC_AN as isize);
                                                                if 0 as ::core::ffi::c_int <= kAC {
                                                                    'port_c_scope_13432: {
                                                                        'port_c_scope_13433: {
                                                                            mu = 0 as ::core::ffi::c_int;
                                                                            while mu
                                                                                < *Num_vOrbs.offset(
                                                                                    Cwan as isize,
                                                                                )
                                                                            {
                                                                                'port_c_scope_13437: {
                                                                                    'port_c_scope_13438: {
                                                                                        nu = 0 as ::core::ffi::c_int;
                                                                                        while nu < *Num_vOrbs.offset(wanB as isize) {
                                                                                            'port_c_scope_13442: {
                                                                                                'port_c_scope_13443: {
                                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                                    while i < tnoA {
                                                                                                        'port_c_scope_13447: {
                                                                                                            'port_c_scope_13448: {
                                                                                                                j = 0 as ::core::ffi::c_int;
                                                                                                                while j < tnoC {
                                                                                                                    'port_c_scope_13452: {
                                                                                                                        tmp = *(*(*(*acoes.offset(MB_AN as isize))
                                                                                                                            .offset(hC_AN as isize))
                                                                                                                            .offset(nu as isize))
                                                                                                                            .offset(j as isize)
                                                                                                                            * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                                                                .offset(MA_AN as isize))
                                                                                                                                .offset(kAC as isize))
                                                                                                                                .offset(i as isize))
                                                                                                                                .offset(j as isize);
                                                                                                                        *(*(*(*overlap_wanniers.offset(Mc_AN as isize))
                                                                                                                            .offset(hB_AN as isize))
                                                                                                                            .offset(mu as isize))
                                                                                                                            .offset(nu as isize)
                                                                                                                            += *(*(*(*acoes.offset(Mc_AN as isize))
                                                                                                                                .offset(hA_AN as isize))
                                                                                                                                .offset(mu as isize))
                                                                                                                                .offset(i as isize) * tmp;
                                                                                                                        *(*(*(*bb.offset(hA_AN as isize)).offset(mu as isize))
                                                                                                                            .offset(nu as isize))
                                                                                                                            .offset(i as isize) += tmp;
                                                                                                                    }
                                                                                                                    j += 1;
                                                                                                                }
                                                                                                            }
                                                                                                        }
                                                                                                        i += 1;
                                                                                                    }
                                                                                                }
                                                                                            }
                                                                                            nu += 1;
                                                                                        }
                                                                                    }
                                                                                }
                                                                                mu += 1;
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                    hC_AN += 1;
                                                }
                                            }
                                        }
                                        hA_AN += 1;
                                    }
                                }
                                'port_c_scope_13161: {
                                    hA_AN = 0 as ::core::ffi::c_int;
                                    while hA_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                        'port_c_scope_13165: {
                                            GA_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                .offset(hA_AN as isize);
                                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                            tnoA = *CGlobals::Spe_Total_NO.offset(wanA as isize);
                                            'port_c_scope_13169: {
                                                mu = 0 as ::core::ffi::c_int;
                                                while mu < *Num_vOrbs.offset(Cwan as isize) {
                                                    'port_c_scope_13258: {
                                                        'port_c_scope_13259: {
                                                            nu = 0 as ::core::ffi::c_int;
                                                            while nu
                                                                < *Num_vOrbs.offset(wanB as isize)
                                                            {
                                                                'port_c_scope_13263: {
                                                                    tmp = 2.0f64 * factor3
                                                                        * *(*(*(*overlap_wanniers.offset(Mc_AN as isize))
                                                                            .offset(hB_AN as isize))
                                                                            .offset(mu as isize))
                                                                            .offset(nu as isize);
                                                                    'port_c_scope_13265: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tnoA {
                                                                            'port_c_scope_13269: {
                                                                                *(*(*(*gra.offset(Mc_AN as isize)).offset(hA_AN as isize))
                                                                                    .offset(mu as isize))
                                                                                    .offset(i as isize)
                                                                                    += tmp
                                                                                        * *(*(*(*bb.offset(hA_AN as isize)).offset(mu as isize))
                                                                                            .offset(nu as isize))
                                                                                            .offset(i as isize);
                                                                            }
                                                                            i += 1;
                                                                        }
                                                                    }
                                                                }
                                                                nu += 1;
                                                            }
                                                        }
                                                    }
                                                    mu += 1;
                                                }
                                            }
                                            if hB_AN == 0 as ::core::ffi::c_int {
                                                'port_c_scope_13172: {
                                                    'port_c_scope_13173: {
                                                        mu = 0 as ::core::ffi::c_int;
                                                        while mu < *Num_vOrbs.offset(Cwan as isize)
                                                        {
                                                            'port_c_scope_13177: {
                                                                tmp = 2.0f64 * factor3;
                                                                'port_c_scope_13179: {
                                                                    i = 0 as ::core::ffi::c_int;
                                                                    while i < tnoA {
                                                                        'port_c_scope_13183: {
                                                                            *(*(*(*gra.offset(Mc_AN as isize)).offset(hA_AN as isize))
                                                                                .offset(mu as isize))
                                                                                .offset(i as isize)
                                                                                -= tmp
                                                                                    * *(*(*(*bb.offset(hA_AN as isize)).offset(mu as isize))
                                                                                        .offset(mu as isize))
                                                                                        .offset(i as isize);
                                                                        }
                                                                        i += 1;
                                                                    }
                                                                }
                                                            }
                                                            mu += 1;
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        hA_AN += 1;
                                    }
                                }
                            }
                            hB_AN += 1;
                        }
                    }
                }
                Mc_AN += 1;
            }
        }
    }
    F3 = 0.0f64;
    'port_c_scope_12713: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_12930: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                'port_c_scope_12933: {
                    hB_AN = 0 as ::core::ffi::c_int;
                    while hB_AN
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_12937: {
                            GB_AN =
                                *(*CGlobals::natn.offset(Gc_AN as isize)).offset(hB_AN as isize);
                            wanB = *CGlobals::WhatSpecies.offset(GB_AN as isize);
                            tnoB = *CGlobals::Spe_Total_NO.offset(wanB as isize);
                            'port_c_scope_12941: {
                                mu = 0 as ::core::ffi::c_int;
                                while mu < *Num_vOrbs.offset(Cwan as isize) {
                                    'port_c_scope_12945: {
                                        'port_c_scope_12946: {
                                            nu = 0 as ::core::ffi::c_int;
                                            while nu < *Num_vOrbs.offset(wanB as isize) {
                                                'port_c_scope_12950: {
                                                    if hB_AN == 0 as ::core::ffi::c_int && mu == nu
                                                    {
                                                        'port_c_scope_12953: {
                                                            tmp = *(*(*(*overlap_wanniers
                                                                .offset(Mc_AN as isize))
                                                            .offset(hB_AN as isize))
                                                            .offset(mu as isize))
                                                            .offset(nu as isize);
                                                            F3 += factor3
                                                                * (1.0f64 - tmp)
                                                                * (1.0f64 - tmp);
                                                        }
                                                    } else {
                                                        'port_c_scope_12954: {
                                                            tmp = *(*(*(*overlap_wanniers
                                                                .offset(Mc_AN as isize))
                                                            .offset(hB_AN as isize))
                                                            .offset(mu as isize))
                                                            .offset(nu as isize);
                                                            F3 += factor3 * tmp * tmp;
                                                        }
                                                    }
                                                }
                                                nu += 1;
                                            }
                                        }
                                    }
                                    mu += 1;
                                }
                            }
                        }
                        hB_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    norm = 0.0f64;
    'port_c_scope_12715: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_12764: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                tno0 = *Num_vOrbs.offset(Cwan as isize);
                'port_c_scope_12768: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_12772: {
                            Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(h_AN as isize);
                            Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                            tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                            'port_c_scope_12776: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_12780: {
                                        'port_c_scope_12781: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j < tno1 {
                                                'port_c_scope_12785: {
                                                    norm += *(*(*(*gra.offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                    .offset(i as isize))
                                                    .offset(j as isize)
                                                        * *(*(*(*gra.offset(Mc_AN as isize))
                                                            .offset(h_AN as isize))
                                                        .offset(i as isize))
                                                        .offset(j as isize);
                                                }
                                                j += 1;
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        h_AN += 1;
                    }
                }
            }
            Mc_AN += 1;
        }
    }
    printf(
        b"step=%4d F1=%16.12f F2=%16.12f F3=%16.12f F=%16.12f norm=%16.12f\n\0" as *const u8
            as *const ::core::ffi::c_char,
        step,
        F1,
        F2,
        F3,
        F1 + F2 + F3,
        norm,
    );
    fflush(CGlobals::stdout);
    free(LMP as *mut ::core::ffi::c_void);
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_int: ompi_predefined_datatype_t;
    }
    unsafe extern "C" {
        pub(super) static mut ompi_mpi_double: ompi_predefined_datatype_t;
    }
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
        pub(super) static mut GridX_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids1: *mut ::core::ffi::c_double;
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
        pub(super) static mut tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut UpV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_applied_pressure: ::core::ffi::c_double;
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
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Given_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucc: ::core::ffi::c_double;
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
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Mixing_weight2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMomentx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_OrbitalMoment: ::core::ffi::c_double;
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
        pub(super) static mut W: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BestNormRD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut History_Uele: [::core::ffi::c_double; 5];
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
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
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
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
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_nzeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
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
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q1_GB: ::core::ffi::c_double;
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
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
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
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNumGrid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Current_Iter: ::core::ffi::c_int;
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
        pub(super) static mut XC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PCC_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_IS: ::core::ffi::c_int;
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
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EC_Sub_Dim: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Energy_Decomposition_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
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
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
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
        pub(super) static mut Num_Mixing_pDM: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_stdout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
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
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut orbitalOpt_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_MD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_per_MDIter: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_History: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_StartPulay: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OrbOpt_OptMethod: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_Force_Skip: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Initial_Hessian_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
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
        pub(super) static mut F_VEF_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_Kin_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_CH_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_U_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_NL_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut F_dftD_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Dis_vs_H: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_fileout_Num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Kgrid3: ::core::ffi::c_int;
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
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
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
        pub(super) static mut scf_coulomb_cutoff_CoreHole: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_coulomb_cutoff: ::core::ffi::c_int;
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
        pub(super) static mut core_hole_state_ev: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Shortest_CellVec: ::core::ffi::c_double;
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
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp: *mut dcomplex;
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
        pub(super) static mut M2G_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Top_Index_HS_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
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
        pub(super) static mut DIIS_History_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AC_flag_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_GF_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut H_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_grid1: ::core::ffi::c_int;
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
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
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
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_spe: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_mul: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut B_l: [::core::ffi::c_int; 30];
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
        pub(super) static mut EKC_core_size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax_EC2_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut S_Rcv_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2ID: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_Top: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Species_End: *mut ::core::ffi::c_int;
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
        pub(super) static mut Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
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
        pub(super) static mut ESM_wall_height: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ESM_wall_position: ::core::ffi::c_double;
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
        pub(super) static mut DFTD_IntDir2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTD_IntDir3: ::core::ffi::c_int;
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
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut np_rows: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk: ::core::ffi::c_int;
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
        pub(super) static mut descS: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descH: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut descC: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut nblk2: ::core::ffi::c_int;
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
        pub(super) static mut my_prow2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol2: ::core::ffi::c_int;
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
        pub(super) static mut bhandle1_2: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut np_rows_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_FWHM: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_AddMaxE: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_max_eV: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_min_eV: ::core::ffi::c_double;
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
    #[no_mangle]
    pub static mut dim_SRS: *mut ::core::ffi::c_int =
        ::core::ptr::null::<::core::ffi::c_int>() as *mut ::core::ffi::c_int;
    #[no_mangle]
    pub static mut RhoPA: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut SPA: *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut SRS: *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut ::core::ffi::c_double;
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
