// Original source: source/Population_Analysis_Wannier.c.
// /**********************************************************************
//   Population_Analysis_Wannier.c:
//
//   Population analysis based on atomic orbitals resembling Wannier functions
//
//   Log of Population_Analysis_Wannier.c:
//
//      03/June/2017  Developed by Taisuke Ozaki
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {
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
    fn Overlap_Cluster(
        OLP: *mut *mut *mut *mut ::core::ffi::c_double,
        S: *mut *mut ::core::ffi::c_double,
        MP: *mut ::core::ffi::c_int,
    );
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
pub unsafe extern "C" fn Population_Analysis_Wannier(mut argv: *mut *mut ::core::ffi::c_char) {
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
    let mut NVPS: [::core::ffi::c_int; 20] = [0; 20];
    let mut LVPS: [::core::ffi::c_int; 20] = [0; 20];
    let mut Num_L_channels: *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
    let mut Num_vOrbs: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut atom_targeted_orbital: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut orbital_targeted_orbital: *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<::core::ffi::c_int>();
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
    'port_c_scope_10535: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_18548: {
                let fresh0 = &raw mut *Num_L_channels.offset(spe as isize);
                *fresh0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(10 as size_t),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_18550: {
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
    'port_c_scope_10538: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_17935: {
                'port_c_scope_17936: {
                    n = 1 as ::core::ffi::c_int;
                    while n <= 6 as ::core::ffi::c_int {
                        'port_c_scope_18482: {
                            'port_c_scope_18483: {
                                l = 0 as ::core::ffi::c_int;
                                while l < n {
                                    'port_c_scope_18487: {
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
                    'port_c_scope_18414: {
                        input_int(
                            b"max.ocupied.N\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut max_occupied_N,
                            0 as ::core::ffi::c_int,
                        );
                        ocupied_flag = 1 as ::core::ffi::c_int;
                    }
                }
                if ocupied_flag == 0 as ::core::ffi::c_int {
                    'port_c_scope_18145: {
                        fp = input_find(
                            b"<occupied.electrons\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if !fp.is_null() {
                            'port_c_scope_18284: {
                                'port_c_scope_18285: {
                                    n = 1 as ::core::ffi::c_int;
                                    while n <= max_occupied_N {
                                        'port_c_scope_18319: {
                                            fscanf(
                                                fp,
                                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut i,
                                            );
                                            if i != n {
                                                'port_c_scope_18354: {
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
                                            'port_c_scope_18322: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < n {
                                                    'port_c_scope_18326: {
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
                                    'port_c_scope_18288: {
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
                    'port_c_scope_18146: {
                        fp = input_find(
                            b"<ocupied.electrons\0" as *const u8 as *const ::core::ffi::c_char,
                        );
                        if !fp.is_null() {
                            'port_c_scope_18149: {
                                'port_c_scope_18150: {
                                    n = 1 as ::core::ffi::c_int;
                                    while n <= max_occupied_N {
                                        'port_c_scope_18188: {
                                            fscanf(
                                                fp,
                                                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut i,
                                            );
                                            if i != n {
                                                'port_c_scope_18224: {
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
                                            'port_c_scope_18191: {
                                                l = 0 as ::core::ffi::c_int;
                                                while l < n {
                                                    'port_c_scope_18195: {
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
                                    'port_c_scope_18153: {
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
                    'port_c_scope_18064: {
                        'port_c_scope_18065: {
                            i = 0 as ::core::ffi::c_int;
                            while i < Number_VPS {
                                'port_c_scope_18069: {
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
                'port_c_scope_17945: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Number_VPS {
                        'port_c_scope_18003: {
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
                'port_c_scope_17947: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= 5 as ::core::ffi::c_int {
                        'port_c_scope_17968: {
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
    dim = 0 as ::core::ffi::c_int;
    'port_c_scope_10540: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_17902: {
                spe = *CGlobals::WhatSpecies.offset(i as isize);
                dim += *CGlobals::Spe_Total_CNO.offset(spe as isize);
            }
            i += 1;
        }
    }
    num = 0 as ::core::ffi::c_int;
    'port_c_scope_10542: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_17869: {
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
    'port_c_scope_10547: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_17643: {
                spe = *CGlobals::WhatSpecies.offset(i as isize);
                ind = 0 as ::core::ffi::c_int;
                'port_c_scope_17646: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= Supported_MaxL {
                        'port_c_scope_17650: {
                            if *(*CGlobals::Spe_Num_CBasis.offset(spe as isize)).offset(l as isize)
                                < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                            {
                                'port_c_scope_17767: {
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
                            'port_c_scope_17653: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                                {
                                    'port_c_scope_17699: {
                                        'port_c_scope_17700: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_17704: {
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
                            'port_c_scope_17654: {
                                mul = 0 as ::core::ffi::c_int;
                                while mul
                                    < *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                        .offset(l as isize)
                                {
                                    'port_c_scope_17658: {
                                        'port_c_scope_17659: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_17663: {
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
    'port_c_scope_10548: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_17440: {
                spe = *CGlobals::WhatSpecies.offset(i as isize);
                ind = 0 as ::core::ffi::c_int;
                'port_c_scope_17443: {
                    l = 0 as ::core::ffi::c_int;
                    while l <= Supported_MaxL {
                        'port_c_scope_17447: {
                            if *(*CGlobals::Spe_Num_CBasis.offset(spe as isize)).offset(l as isize)
                                < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                            {
                                'port_c_scope_17570: {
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
                            'port_c_scope_17449: {
                                mul = 0 as ::core::ffi::c_int;
                                while mul
                                    < *(*Num_L_channels.offset(spe as isize)).offset(l as isize)
                                {
                                    'port_c_scope_17531: {
                                        'port_c_scope_17532: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_17536: {
                                                    ind += 1;
                                                }
                                                m += 1;
                                            }
                                        }
                                    }
                                    mul += 1;
                                }
                            }
                            'port_c_scope_17450: {
                                mul = *(*Num_L_channels.offset(spe as isize)).offset(l as isize);
                                while mul
                                    < *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                        .offset(l as isize)
                                {
                                    'port_c_scope_17454: {
                                        'port_c_scope_17455: {
                                            m = 0 as ::core::ffi::c_int;
                                            while m < 2 as ::core::ffi::c_int * l
                                                + 1 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_17459: {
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
    Opt_Object_Function(Nto, atom_targeted_orbital, orbital_targeted_orbital);
    MPI_Finalize();
    exit(0 as ::core::ffi::c_int);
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
    'port_c_scope_13598: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_17075: {
                let fresh7 = &raw mut *CGlobals::RhoPA.offset(k as isize);
                *fresh7 = malloc(
                    (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (CGlobals::Matomnum
                                + CGlobals::MatomnumF
                                + CGlobals::MatomnumS
                                + 1 as ::core::ffi::c_int) as size_t,
                        ),
                ) as *mut *mut *mut *mut ::core::ffi::c_double;
                *CGlobals::FNAN.offset(0 as ::core::ffi::c_int as isize) = 0 as ::core::ffi::c_int;
                'port_c_scope_17078: {
                    Mc_AN = 0 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF + CGlobals::MatomnumS {
                        'port_c_scope_17082: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_17272: {
                                    Gc_AN = 0 as ::core::ffi::c_int;
                                    tno0 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_17273: {
                                    Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                                    Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                    tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                                }
                            }
                            let fresh8 = &raw mut *(*CGlobals::RhoPA.offset(k as isize))
                                .offset(Mc_AN as isize);
                            *fresh8 = malloc(
                                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                    as size_t)
                                    .wrapping_mul(
                                        (*CGlobals::FNAN.offset(Gc_AN as isize)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            )
                                as *mut *mut *mut ::core::ffi::c_double;
                            'port_c_scope_17085: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_17089: {
                                        if Mc_AN == 0 as ::core::ffi::c_int {
                                            'port_c_scope_17193: {
                                                tno1 = 1 as ::core::ffi::c_int;
                                            }
                                        } else {
                                            'port_c_scope_17194: {
                                                Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                                    .offset(h_AN as isize);
                                                Hwan =
                                                    *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                                tno1 =
                                                    *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                            }
                                        }
                                        let fresh9 = &raw mut *(*(*CGlobals::RhoPA
                                            .offset(k as isize))
                                        .offset(Mc_AN as isize))
                                        .offset(h_AN as isize);
                                        *fresh9 = malloc(
                                            (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno0 as size_t),
                                        )
                                            as *mut *mut ::core::ffi::c_double;
                                        'port_c_scope_17092: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_17096: {
                                                    let fresh10 =
                                                        &raw mut *(*(*(*CGlobals::RhoPA
                                                            .offset(k as isize))
                                                        .offset(Mc_AN as isize))
                                                        .offset(h_AN as isize))
                                                        .offset(i as isize);
                                                    *fresh10 =
                                                        malloc(
                                                            (::core::mem::size_of::<
                                                                ::core::ffi::c_double,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(tno1 as size_t),
                                                        )
                                                            as *mut ::core::ffi::c_double;
                                                    'port_c_scope_17098: {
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
    'port_c_scope_13601: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum + CGlobals::MatomnumF + CGlobals::MatomnumS {
            'port_c_scope_16815: {
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_16989: {
                        Gc_AN = 0 as ::core::ffi::c_int;
                        tno0 = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_16990: {
                        Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                        Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                    }
                }
                let fresh11 = &raw mut *CGlobals::SPA.offset(Mc_AN as isize);
                *fresh11 = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (*CGlobals::FNAN.offset(Gc_AN as isize) + 1 as ::core::ffi::c_int)
                                as size_t,
                        ),
                ) as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_16818: {
                    h_AN = 0 as ::core::ffi::c_int;
                    while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                        'port_c_scope_16822: {
                            if Mc_AN == 0 as ::core::ffi::c_int {
                                'port_c_scope_16914: {
                                    tno1 = 1 as ::core::ffi::c_int;
                                }
                            } else {
                                'port_c_scope_16915: {
                                    Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(h_AN as isize);
                                    Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                    tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                }
                            }
                            let fresh12 = &raw mut *(*CGlobals::SPA.offset(Mc_AN as isize))
                                .offset(h_AN as isize);
                            *fresh12 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(tno0 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_16825: {
                                i = 0 as ::core::ffi::c_int;
                                while i < tno0 {
                                    'port_c_scope_16829: {
                                        let fresh13 = &raw mut *(*(*CGlobals::SPA
                                            .offset(Mc_AN as isize))
                                        .offset(h_AN as isize))
                                        .offset(i as isize);
                                        *fresh13 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(tno1 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_16831: {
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
    'port_c_scope_13602: {
        k = 0 as ::core::ffi::c_int;
        while k <= CGlobals::SpinP_switch {
            'port_c_scope_16600: {
                'port_c_scope_16601: {
                    Mc_AN = 1 as ::core::ffi::c_int;
                    while Mc_AN <= CGlobals::Matomnum {
                        'port_c_scope_16605: {
                            Gc_AN = *CGlobals::S_M2G.offset(Mc_AN as isize);
                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                            tno0 = *CGlobals::Spe_Total_NO.offset(Cwan as isize);
                            'port_c_scope_16609: {
                                h_AN = 0 as ::core::ffi::c_int;
                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                    'port_c_scope_16613: {
                                        Gh_AN = *(*CGlobals::natn.offset(Gc_AN as isize))
                                            .offset(h_AN as isize);
                                        Hwan = *CGlobals::WhatSpecies.offset(Gh_AN as isize);
                                        tno1 = *CGlobals::Spe_Total_NO.offset(Hwan as isize);
                                        'port_c_scope_16617: {
                                            i = 0 as ::core::ffi::c_int;
                                            while i < tno0 {
                                                'port_c_scope_16621: {
                                                    'port_c_scope_16622: {
                                                        j = 0 as ::core::ffi::c_int;
                                                        while j < tno1 {
                                                            'port_c_scope_16626: {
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
    'port_c_scope_13603: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_16249: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_16254: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16359: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_16370: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_16406: {
                                            'port_c_scope_16407: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_16411: {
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
                                                        'port_c_scope_16416: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_16420: {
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
                            'port_c_scope_16360: {
                                *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_16301: {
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
                            'port_c_scope_16302: {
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
                    'port_c_scope_16255: {
                        *Snd_H_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_H_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_13605: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_15643: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_15648: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_15951: {
                                size1 = *Snd_H_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_15955: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_15986: {
                                            'port_c_scope_15987: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                                    + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                                {
                                                    'port_c_scope_15991: {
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
                                                        'port_c_scope_15996: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_16000: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_16004: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_16008: {
                                                                                'port_c_scope_16009: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_16013: {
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
                            'port_c_scope_15685: {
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
                                'port_c_scope_15690: {
                                    spin = 0 as ::core::ffi::c_int;
                                    while spin <= CGlobals::SpinP_switch {
                                        'port_c_scope_15701: {
                                            Mc_AN = *CGlobals::S_TopMAN.offset(IDR as isize)
                                                - 1 as ::core::ffi::c_int;
                                            'port_c_scope_15703: {
                                                n = 0 as ::core::ffi::c_int;
                                                while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                                    + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                                {
                                                    'port_c_scope_15707: {
                                                        Mc_AN += 1;
                                                        Gc_AN = *(*CGlobals::Rcv_GAN
                                                            .offset(IDR as isize))
                                                        .offset(n as isize);
                                                        Cwan = *CGlobals::WhatSpecies
                                                            .offset(Gc_AN as isize);
                                                        tno1 = *CGlobals::Spe_Total_CNO
                                                            .offset(Cwan as isize);
                                                        'port_c_scope_15712: {
                                                            h_AN = 0 as ::core::ffi::c_int;
                                                            while h_AN
                                                                <= *CGlobals::FNAN
                                                                    .offset(Gc_AN as isize)
                                                            {
                                                                'port_c_scope_15716: {
                                                                    Gh_AN = *(*CGlobals::natn
                                                                        .offset(Gc_AN as isize))
                                                                    .offset(h_AN as isize);
                                                                    Hwan = *CGlobals::WhatSpecies
                                                                        .offset(Gh_AN as isize);
                                                                    tno2 = *CGlobals::Spe_Total_CNO
                                                                        .offset(Hwan as isize);
                                                                    'port_c_scope_15720: {
                                                                        i = 0 as ::core::ffi::c_int;
                                                                        while i < tno1 {
                                                                            'port_c_scope_15724: {
                                                                                'port_c_scope_15725: {
                                                                                    j = 0 as ::core::ffi::c_int;
                                                                                    while j < tno2 {
                                                                                        'port_c_scope_15729: {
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
                            'port_c_scope_15653: {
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
    'port_c_scope_13606: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_15283: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_15288: {
                        tag = 999 as ::core::ffi::c_int;
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_15394: {
                                size1 = 0 as ::core::ffi::c_int;
                                'port_c_scope_15405: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                        + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    {
                                        'port_c_scope_15441: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_15446: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_15450: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_15454: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_15458: {
                                                                    'port_c_scope_15459: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_15463: {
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
                            'port_c_scope_15395: {
                                *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                            }
                        }
                        if *CGlobals::F_Rcv_Num.offset(IDR as isize)
                            + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_15335: {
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
                            'port_c_scope_15336: {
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
                    'port_c_scope_15289: {
                        *Snd_S_Size.offset(IDS as isize) = 0 as ::core::ffi::c_int;
                        *Rcv_S_Size.offset(IDR as isize) = 0 as ::core::ffi::c_int;
                    }
                }
            }
            ID += 1;
        }
    }
    tag = 999 as ::core::ffi::c_int;
    'port_c_scope_13608: {
        ID = 0 as ::core::ffi::c_int;
        while ID < numprocs {
            'port_c_scope_14678: {
                IDS = (myid + ID) % numprocs;
                IDR = (myid - ID + numprocs) % numprocs;
                if ID != 0 as ::core::ffi::c_int {
                    'port_c_scope_14683: {
                        if *CGlobals::F_Snd_Num.offset(IDS as isize)
                            + *CGlobals::S_Snd_Num.offset(IDS as isize)
                            != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_14995: {
                                size1 = *Snd_S_Size.offset(IDS as isize);
                                tmp_array = malloc(
                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                        .wrapping_mul(size1 as size_t),
                                )
                                    as *mut ::core::ffi::c_double;
                                num = 0 as ::core::ffi::c_int;
                                'port_c_scope_14999: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Snd_Num.offset(IDS as isize)
                                        + *CGlobals::S_Snd_Num.offset(IDS as isize)
                                    {
                                        'port_c_scope_15032: {
                                            Mc_AN = *(*CGlobals::Snd_MAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Gc_AN = *(*CGlobals::Snd_GAN.offset(IDS as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_15037: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_15041: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_15045: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_15049: {
                                                                    'port_c_scope_15050: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_15054: {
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
                            'port_c_scope_14727: {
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
                                'port_c_scope_14733: {
                                    n = 0 as ::core::ffi::c_int;
                                    while n < *CGlobals::F_Rcv_Num.offset(IDR as isize)
                                        + *CGlobals::S_Rcv_Num.offset(IDR as isize)
                                    {
                                        'port_c_scope_14745: {
                                            Mc_AN += 1;
                                            Gc_AN = *(*CGlobals::Rcv_GAN.offset(IDR as isize))
                                                .offset(n as isize);
                                            Cwan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                            tno1 = *CGlobals::Spe_Total_CNO.offset(Cwan as isize);
                                            'port_c_scope_14750: {
                                                h_AN = 0 as ::core::ffi::c_int;
                                                while h_AN <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                                {
                                                    'port_c_scope_14754: {
                                                        Gh_AN = *(*CGlobals::natn
                                                            .offset(Gc_AN as isize))
                                                        .offset(h_AN as isize);
                                                        Hwan = *CGlobals::WhatSpecies
                                                            .offset(Gh_AN as isize);
                                                        tno2 = *CGlobals::Spe_Total_CNO
                                                            .offset(Hwan as isize);
                                                        'port_c_scope_14758: {
                                                            i = 0 as ::core::ffi::c_int;
                                                            while i < tno1 {
                                                                'port_c_scope_14762: {
                                                                    'port_c_scope_14763: {
                                                                        j = 0 as ::core::ffi::c_int;
                                                                        while j < tno2 {
                                                                            'port_c_scope_14767: {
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
                            'port_c_scope_14688: {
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
    'port_c_scope_13612: {
        Mc_AN = 0 as ::core::ffi::c_int;
        while Mc_AN < CGlobals::Matomnum + 1 as ::core::ffi::c_int {
            'port_c_scope_14491: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                if Mc_AN == 0 as ::core::ffi::c_int {
                    'port_c_scope_14553: {
                        Bnum = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_14554: {
                        Bnum = 0 as ::core::ffi::c_int;
                        'port_c_scope_14556: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= *CGlobals::FNAN.offset(Gc_AN as isize) {
                                'port_c_scope_14560: {
                                    Gi = *(*CGlobals::natn.offset(Gc_AN as isize))
                                        .offset(i as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(Gi as isize);
                                    Bnum += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                                }
                                i += 1;
                            }
                        }
                    }
                }
                let fresh14 = &raw mut *CGlobals::SRS.offset(Mc_AN as isize);
                *fresh14 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(Bnum as size_t),
                ) as *mut *mut ::core::ffi::c_double;
                'port_c_scope_14495: {
                    i = 0 as ::core::ffi::c_int;
                    while i < Bnum {
                        'port_c_scope_14508: {
                            let fresh15 = &raw mut *(*CGlobals::SRS.offset(Mc_AN as isize))
                                .offset(i as isize);
                            *fresh15 = malloc(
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
    'port_c_scope_13613: {
        Mc_AN = 1 as ::core::ffi::c_int;
        while Mc_AN <= CGlobals::Matomnum {
            'port_c_scope_13649: {
                Gc_AN = *CGlobals::M2G.offset(Mc_AN as isize);
                wan = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                Anum = 1 as ::core::ffi::c_int;
                'port_c_scope_13653: {
                    i = 0 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_14397: {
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
                'port_c_scope_13657: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_14346: {
                            let fresh16 = &raw mut *S_DC.offset(i as isize);
                            *fresh16 = malloc(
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
                'port_c_scope_13659: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_14307: {
                            let fresh17 = &raw mut *Rho_DC.offset(i as isize);
                            *fresh17 = malloc(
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
                'port_c_scope_13661: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_14268: {
                            let fresh18 = &raw mut *C.offset(i as isize);
                            *fresh18 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(n2 as size_t),
                            ) as *mut ::core::ffi::c_double;
                        }
                        i += 1;
                    }
                }
                'port_c_scope_13662: {
                    i = 0 as ::core::ffi::c_int;
                    while i
                        <= *CGlobals::FNAN.offset(Gc_AN as isize)
                            + *CGlobals::SNAN.offset(Gc_AN as isize)
                    {
                        'port_c_scope_13940: {
                            ig = *(*CGlobals::natn.offset(Gc_AN as isize)).offset(i as isize);
                            ian = *CGlobals::Spe_Total_CNO
                                .offset(*CGlobals::WhatSpecies.offset(ig as isize) as isize);
                            Anum = *MP.offset(i as isize);
                            ih = *CGlobals::S_G2M.offset(ig as isize);
                            'port_c_scope_13945: {
                                j = 0 as ::core::ffi::c_int;
                                while j
                                    <= *CGlobals::FNAN.offset(Gc_AN as isize)
                                        + *CGlobals::SNAN.offset(Gc_AN as isize)
                                {
                                    'port_c_scope_13949: {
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
                                            'port_c_scope_13956: {
                                                'port_c_scope_14026: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < ian {
                                                        'port_c_scope_14030: {
                                                            'port_c_scope_14031: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < jan {
                                                                    'port_c_scope_14035: {
                                                                        *(*S_DC.offset((Anum + m) as isize))
                                                                            .offset((Bnum + n) as isize) = *(*(*(*CGlobals::SPA
                                                                            .offset(ih as isize))
                                                                            .offset(kl as isize))
                                                                            .offset(m as isize))
                                                                            .offset(n as isize);
                                                                        *(*Rho_DC.offset((Anum + m) as isize))
                                                                            .offset((Bnum + n) as isize) = *(*(*(*(*CGlobals::RhoPA
                                                                            .offset(0 as ::core::ffi::c_int as isize))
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
                                            'port_c_scope_13957: {
                                                'port_c_scope_13958: {
                                                    m = 0 as ::core::ffi::c_int;
                                                    while m < ian {
                                                        'port_c_scope_13962: {
                                                            'port_c_scope_13963: {
                                                                n = 0 as ::core::ffi::c_int;
                                                                while n < jan {
                                                                    'port_c_scope_13967: {
                                                                        *(*S_DC.offset((Anum + m) as isize))
                                                                            .offset((Bnum + n) as isize) = 0.0f64;
                                                                        *(*Rho_DC.offset((Anum + m) as isize))
                                                                            .offset((Bnum + n) as isize) = 0.0f64;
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
                'port_c_scope_13663: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= NUM {
                        'port_c_scope_13861: {
                            'port_c_scope_13862: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= NUM {
                                    'port_c_scope_13866: {
                                        sum = 0.0f64;
                                        'port_c_scope_13868: {
                                            k = 1 as ::core::ffi::c_int;
                                            while k <= NUM {
                                                'port_c_scope_13885: {
                                                    sum += *(*S_DC.offset(i as isize))
                                                        .offset(k as isize)
                                                        * *(*Rho_DC.offset(k as isize))
                                                            .offset(j as isize);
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
                'port_c_scope_13664: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= *CGlobals::dim_SRS.offset(Mc_AN as isize) {
                        'port_c_scope_13759: {
                            'port_c_scope_13760: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= *CGlobals::dim_SRS.offset(Mc_AN as isize) {
                                    'port_c_scope_13764: {
                                        sum = 0.0f64;
                                        'port_c_scope_13766: {
                                            k = 1 as ::core::ffi::c_int;
                                            while k <= NUM {
                                                'port_c_scope_13795: {
                                                    sum += *(*C.offset(i as isize))
                                                        .offset(k as isize)
                                                        * *(*S_DC.offset(k as isize))
                                                            .offset(j as isize);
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
                'port_c_scope_13665: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_13736: {
                            free(*S_DC.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                free(S_DC as *mut ::core::ffi::c_void);
                'port_c_scope_13667: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_13705: {
                            free(*Rho_DC.offset(i as isize) as *mut ::core::ffi::c_void);
                        }
                        i += 1;
                    }
                }
                'port_c_scope_13668: {
                    i = 0 as ::core::ffi::c_int;
                    while i < n2 {
                        'port_c_scope_13680: {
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
    let mut MP: *mut ::core::ffi::c_int = ::core::ptr::null_mut::<::core::ffi::c_int>();
    let mut acoes: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut gra: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut overlap_wanniers: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut occupation: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut similarity: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut Sv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut Dv: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut SDS: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut norm: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    MP = malloc(
        (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut ::core::ffi::c_int;
    dim = 1 as ::core::ffi::c_int;
    'port_c_scope_10649: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_13514: {
                *MP.offset(i as isize) = dim;
                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                dim += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
            }
            i += 1;
        }
    }
    dim = dim - 1 as ::core::ffi::c_int;
    acoes = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10652: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_13432: {
                let fresh2 = &raw mut *acoes.offset(i as isize);
                *fresh2 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_13434: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim + 2 as ::core::ffi::c_int {
                        'port_c_scope_13438: {
                            *(*acoes.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    overlap_wanniers = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10654: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_13356: {
                let fresh3 = &raw mut *overlap_wanniers.offset(i as isize);
                *fresh3 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_13358: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim + 2 as ::core::ffi::c_int {
                        'port_c_scope_13362: {
                            *(*overlap_wanniers.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    gra = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_10656: {
        i = 0 as ::core::ffi::c_int;
        while i < (dim + 2 as ::core::ffi::c_int) * (dim + 2 as ::core::ffi::c_int) {
            'port_c_scope_13306: {
                *gra.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    occupation = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    similarity = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_10659: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            *occupation.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    'port_c_scope_10660: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            *similarity.offset(i as isize) = 0.0f64;
            i += 1;
        }
    }
    Sv = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10662: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_13158: {
                let fresh4 = &raw mut *Sv.offset(i as isize);
                *fresh4 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_13160: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim + 2 as ::core::ffi::c_int {
                        'port_c_scope_13164: {
                            *(*Sv.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Dv = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10664: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_13082: {
                let fresh5 = &raw mut *Dv.offset(i as isize);
                *fresh5 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_13084: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim + 2 as ::core::ffi::c_int {
                        'port_c_scope_13088: {
                            *(*Dv.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    SDS = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
            .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_10666: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_13005: {
                let fresh6 = &raw mut *SDS.offset(i as isize);
                *fresh6 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul((dim + 2 as ::core::ffi::c_int) as size_t),
                ) as *mut ::core::ffi::c_double;
                'port_c_scope_13007: {
                    j = 0 as ::core::ffi::c_int;
                    while j < dim + 2 as ::core::ffi::c_int {
                        'port_c_scope_13011: {
                            *(*SDS.offset(i as isize)).offset(j as isize) = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    Overlap_Cluster(
        *CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize),
        Sv,
        MP,
    );
    Overlap_Cluster(
        *(*CGlobals::DM.offset(0 as ::core::ffi::c_int as isize))
            .offset(0 as ::core::ffi::c_int as isize),
        Dv,
        MP,
    );
    'port_c_scope_10669: {
        i = 1 as ::core::ffi::c_int;
        while i <= dim {
            'port_c_scope_12898: {
                'port_c_scope_12899: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= dim {
                        'port_c_scope_12903: {
                            sum = 0.0f64;
                            'port_c_scope_12905: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= dim {
                                    'port_c_scope_12922: {
                                        sum += *(*Sv.offset(i as isize)).offset(k as isize)
                                            * *(*Dv.offset(k as isize)).offset(j as isize);
                                    }
                                    k += 1;
                                }
                            }
                            *(*SDS.offset(i as isize)).offset(j as isize) = sum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10670: {
        i = 1 as ::core::ffi::c_int;
        while i <= dim {
            'port_c_scope_12819: {
                'port_c_scope_12820: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= dim {
                        'port_c_scope_12824: {
                            sum = 0.0f64;
                            'port_c_scope_12826: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= dim {
                                    'port_c_scope_12843: {
                                        sum += *(*SDS.offset(i as isize)).offset(k as isize)
                                            * *(*Sv.offset(k as isize)).offset(j as isize);
                                    }
                                    k += 1;
                                }
                            }
                            *(*Dv.offset(i as isize)).offset(j as isize) = sum;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10671: {
        i = 1 as ::core::ffi::c_int;
        while i <= dim {
            'port_c_scope_12769: {
                'port_c_scope_12770: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= dim {
                        'port_c_scope_12774: {
                            *(*SDS.offset((i - 1 as ::core::ffi::c_int) as isize))
                                .offset((j - 1 as ::core::ffi::c_int) as isize) =
                                *(*Dv.offset(i as isize)).offset(j as isize);
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    'port_c_scope_10672: {
        i = 0 as ::core::ffi::c_int;
        while i < dim {
            'port_c_scope_12710: {
                Gc_AN = *atom_targeted_orbital.offset(i as isize);
                k = *orbital_targeted_orbital.offset(i as isize);
                j = *MP.offset(Gc_AN as isize) - 1 as ::core::ffi::c_int + k;
                *(*acoes.offset(i as isize)).offset(j as isize) = 1.0f64;
            }
            i += 1;
        }
    }
    'port_c_scope_10673: {
        step = 1 as ::core::ffi::c_int;
        while step < 2000 as ::core::ffi::c_int {
            'port_c_scope_11058: {
                Calc_Gradient(
                    step,
                    dim,
                    Nto,
                    acoes,
                    gra,
                    occupation,
                    similarity,
                    overlap_wanniers,
                    SDS,
                    MP,
                    atom_targeted_orbital,
                    orbital_targeted_orbital,
                );
                'port_c_scope_11060: {
                    gamma = 0 as ::core::ffi::c_int;
                    while gamma < dim {
                        'port_c_scope_11064: {
                            'port_c_scope_11065: {
                                i = 0 as ::core::ffi::c_int;
                                while i < dim {
                                    'port_c_scope_11069: {
                                        if step < 100 as ::core::ffi::c_int {
                                            *(*acoes.offset(gamma as isize)).offset(i as isize) =
                                                *(*acoes.offset(gamma as isize)).offset(i as isize)
                                                    - 0.0004f64
                                                        * *gra.offset((gamma * dim + i) as isize);
                                        } else {
                                            *(*acoes.offset(gamma as isize)).offset(i as isize) =
                                                *(*acoes.offset(gamma as isize)).offset(i as isize)
                                                    - 0.0010f64
                                                        * *gra.offset((gamma * dim + i) as isize);
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                        gamma += 1;
                    }
                }
            }
            step += 1;
        }
    }
    'port_c_scope_10674: {
        let mut gamma: ::core::ffi::c_int = 0;
        let mut i: ::core::ffi::c_int = 0;
        'port_c_scope_11004: {
            gamma = 0 as ::core::ffi::c_int;
            while gamma < dim {
                'port_c_scope_11008: {
                    'port_c_scope_11009: {
                        i = 0 as ::core::ffi::c_int;
                        while i < dim {
                            'port_c_scope_11019: {
                                printf(
                                    b"%6.3f \0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*acoes.offset(gamma as isize)).offset(i as isize),
                                );
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
                gamma += 1;
            }
        }
    }
    sum = 0.0f64;
    'port_c_scope_10676: {
        i = 0 as ::core::ffi::c_int;
        while i < dim {
            'port_c_scope_10961: {
                sum += *occupation.offset(i as isize);
                printf(
                    b"i=%2d occupation=%15.12f similarity=%15.12f\n\0" as *const u8
                        as *const ::core::ffi::c_char,
                    i,
                    *occupation.offset(i as isize),
                    *similarity.offset(i as isize),
                );
            }
            i += 1;
        }
    }
    printf(
        b"sum of occups = %15.12f\n\0" as *const u8 as *const ::core::ffi::c_char,
        sum,
    );
    'port_c_scope_10678: {
        let mut mu: ::core::ffi::c_int = 0;
        let mut nu: ::core::ffi::c_int = 0;
        printf(b"overlap_wanniers\n\0" as *const u8 as *const ::core::ffi::c_char);
        'port_c_scope_10890: {
            mu = 0 as ::core::ffi::c_int;
            while mu < Nto {
                'port_c_scope_10894: {
                    'port_c_scope_10895: {
                        nu = 0 as ::core::ffi::c_int;
                        while nu < Nto {
                            'port_c_scope_10907: {
                                printf(
                                    b"%15.12f \0" as *const u8 as *const ::core::ffi::c_char,
                                    *(*overlap_wanniers.offset(mu as isize)).offset(nu as isize),
                                );
                            }
                            nu += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
                mu += 1;
            }
        }
    }
    free(MP as *mut ::core::ffi::c_void);
    'port_c_scope_10680: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_10858: {
                free(*acoes.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(acoes as *mut ::core::ffi::c_void);
    'port_c_scope_10682: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_10825: {
                free(*overlap_wanniers.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(overlap_wanniers as *mut ::core::ffi::c_void);
    free(gra as *mut ::core::ffi::c_void);
    free(occupation as *mut ::core::ffi::c_void);
    free(similarity as *mut ::core::ffi::c_void);
    'port_c_scope_10687: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_10771: {
                free(*Sv.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Sv as *mut ::core::ffi::c_void);
    'port_c_scope_10689: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_10738: {
                free(*Dv.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(Dv as *mut ::core::ffi::c_void);
    'port_c_scope_10691: {
        i = 0 as ::core::ffi::c_int;
        while i < dim + 2 as ::core::ffi::c_int {
            'port_c_scope_10703: {
                free(*SDS.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(SDS as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Calc_Gradient(
    mut step: ::core::ffi::c_int,
    mut dim: ::core::ffi::c_int,
    mut Nto: ::core::ffi::c_int,
    mut acoes: *mut *mut ::core::ffi::c_double,
    mut gra: *mut ::core::ffi::c_double,
    mut occupation: *mut ::core::ffi::c_double,
    mut similarity: *mut ::core::ffi::c_double,
    mut overlap_wanniers: *mut *mut ::core::ffi::c_double,
    mut SDS: *mut *mut ::core::ffi::c_double,
    mut MP: *mut ::core::ffi::c_int,
    mut atom_targeted_orbital: *mut ::core::ffi::c_int,
    mut orbital_targeted_orbital: *mut ::core::ffi::c_int,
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
    let mut Mc_AN: ::core::ffi::c_int = 0;
    let mut hA_AN: ::core::ffi::c_int = 0;
    let mut hB_AN: ::core::ffi::c_int = 0;
    let mut sum1: ::core::ffi::c_double = 0.;
    let mut sum2: ::core::ffi::c_double = 0.;
    let mut sum3: ::core::ffi::c_double = 0.;
    let mut F1: ::core::ffi::c_double = 0.;
    let mut F2: ::core::ffi::c_double = 0.;
    let mut F3: ::core::ffi::c_double = 0.;
    let mut norm: ::core::ffi::c_double = 0.;
    let mut factor1: ::core::ffi::c_double = 0.;
    let mut factor2: ::core::ffi::c_double = 0.;
    let mut factor3: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    MPI_Barrier(CGlobals::mpi_comm_level1);
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    factor1 = 0.2f64;
    factor2 = 0.2f64;
    factor3 = 100.0f64;
    'port_c_scope_11223: {
        i = 0 as ::core::ffi::c_int;
        while i < (dim + 2 as ::core::ffi::c_int) * (dim + 2 as ::core::ffi::c_int) {
            'port_c_scope_12638: {
                *gra.offset(i as isize) = 0.0f64;
            }
            i += 1;
        }
    }
    F1 = 0.0f64;
    'port_c_scope_11225: {
        mu = 0 as ::core::ffi::c_int;
        while mu < Nto {
            'port_c_scope_12453: {
                sum1 = 0.0f64;
                'port_c_scope_12455: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_12493: {
                            sum2 = 0.0f64;
                            'port_c_scope_12495: {
                                j = 0 as ::core::ffi::c_int;
                                while j < dim {
                                    'port_c_scope_12542: {
                                        sum1 += *(*acoes.offset(mu as isize)).offset(i as isize)
                                            * *(*acoes.offset(mu as isize)).offset(j as isize)
                                            * *(*SDS.offset(i as isize)).offset(j as isize);
                                        sum2 += *(*acoes.offset(mu as isize)).offset(j as isize)
                                            * *(*SDS.offset(i as isize)).offset(j as isize);
                                    }
                                    j += 1;
                                }
                            }
                            if mu < Nto {
                                *gra.offset((mu * dim + i) as isize) = -factor1 * sum2;
                            } else {
                                *gra.offset((mu * dim + i) as isize) = factor1 * sum2;
                            }
                        }
                        i += 1;
                    }
                }
                if mu < Nto {
                    'port_c_scope_12467: {
                        F1 -= factor1 * sum1;
                    }
                } else {
                    'port_c_scope_12468: {
                        F1 += factor1 * sum1;
                    }
                }
                *occupation.offset(mu as isize) = sum1;
            }
            mu += 1;
        }
    }
    norm = 0.0f64;
    'port_c_scope_11227: {
        gamma = 0 as ::core::ffi::c_int;
        while gamma < dim {
            'port_c_scope_12397: {
                'port_c_scope_12398: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_12402: {
                            norm += *gra.offset((gamma * dim + i) as isize)
                                * *gra.offset((gamma * dim + i) as isize);
                        }
                        i += 1;
                    }
                }
            }
            gamma += 1;
        }
    }
    F2 = 0.0f64;
    'port_c_scope_11229: {
        gamma = 0 as ::core::ffi::c_int;
        while gamma < Nto {
            'port_c_scope_12008: {
                TGc_AN = *atom_targeted_orbital.offset(gamma as isize);
                TOrb = *orbital_targeted_orbital.offset(gamma as isize);
                ID = *CGlobals::G2ID.offset(TGc_AN as isize);
                Mc_AN = *CGlobals::F_G2M.offset(TGc_AN as isize);
                sum1 = 0.0f64;
                if ID == myid {
                    'port_c_scope_12034: {
                        'port_c_scope_12035: {
                            hA_AN = 0 as ::core::ffi::c_int;
                            while hA_AN <= *CGlobals::FNAN.offset(TGc_AN as isize) {
                                'port_c_scope_12039: {
                                    GA_AN = *(*CGlobals::natn.offset(TGc_AN as isize))
                                        .offset(hA_AN as isize);
                                    wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                    'port_c_scope_12042: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Total_CNO.offset(wanA as isize) {
                                            'port_c_scope_12046: {
                                                sum2 = 0.0f64;
                                                'port_c_scope_12048: {
                                                    hB_AN = 0 as ::core::ffi::c_int;
                                                    while hB_AN
                                                        <= *CGlobals::FNAN.offset(TGc_AN as isize)
                                                    {
                                                        'port_c_scope_12084: {
                                                            GB_AN = *(*CGlobals::natn
                                                                .offset(TGc_AN as isize))
                                                            .offset(hB_AN as isize);
                                                            wanB = *CGlobals::WhatSpecies
                                                                .offset(GB_AN as isize);
                                                            'port_c_scope_12087: {
                                                                j = 0 as ::core::ffi::c_int;
                                                                while j < *CGlobals::Spe_Total_CNO
                                                                    .offset(wanB as isize)
                                                                {
                                                                    'port_c_scope_12091: {
                                                                        l = *MP.offset(GA_AN as isize) - 1 as ::core::ffi::c_int
                                                                            + i;
                                                                        m = *MP.offset(GB_AN as isize) - 1 as ::core::ffi::c_int
                                                                            + j;
                                                                        sum1
                                                                            += *(*acoes.offset(gamma as isize)).offset(l as isize)
                                                                                * *(*acoes.offset(gamma as isize)).offset(m as isize)
                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(hA_AN as isize))
                                                                                    .offset(TOrb as isize))
                                                                                    .offset(i as isize)
                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(hB_AN as isize))
                                                                                    .offset(TOrb as isize))
                                                                                    .offset(j as isize);
                                                                        sum2
                                                                            += *(*acoes.offset(gamma as isize)).offset(m as isize)
                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(hA_AN as isize))
                                                                                    .offset(TOrb as isize))
                                                                                    .offset(i as isize)
                                                                                * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                    .offset(Mc_AN as isize))
                                                                                    .offset(hB_AN as isize))
                                                                                    .offset(TOrb as isize))
                                                                                    .offset(j as isize);
                                                                    }
                                                                    j += 1;
                                                                }
                                                            }
                                                        }
                                                        hB_AN += 1;
                                                    }
                                                }
                                                l = *MP.offset(GA_AN as isize)
                                                    - 1 as ::core::ffi::c_int
                                                    + i;
                                                *gra.offset((gamma * dim + l) as isize) -=
                                                    factor2 * sum2;
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                hA_AN += 1;
                            }
                        }
                    }
                }
                *similarity.offset(gamma as isize) = sum1;
                F2 -= factor2 * sum1;
            }
            gamma += 1;
        }
    }
    norm = 0.0f64;
    'port_c_scope_11231: {
        gamma = 0 as ::core::ffi::c_int;
        while gamma < dim {
            'port_c_scope_11952: {
                'port_c_scope_11953: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_11957: {
                            norm += *gra.offset((gamma * dim + i) as isize)
                                * *gra.offset((gamma * dim + i) as isize);
                        }
                        i += 1;
                    }
                }
            }
            gamma += 1;
        }
    }
    F3 = 0.0f64;
    'port_c_scope_11233: {
        mu = 0 as ::core::ffi::c_int;
        while mu < Nto {
            'port_c_scope_11685: {
                'port_c_scope_11686: {
                    nu = 0 as ::core::ffi::c_int;
                    while nu < Nto {
                        'port_c_scope_11690: {
                            sum1 = 0.0f64;
                            'port_c_scope_11692: {
                                MA_AN = 1 as ::core::ffi::c_int;
                                while MA_AN <= CGlobals::Matomnum {
                                    'port_c_scope_11753: {
                                        GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                                        wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                                        'port_c_scope_11756: {
                                            hB_AN = 0 as ::core::ffi::c_int;
                                            while hB_AN <= *CGlobals::FNAN.offset(GA_AN as isize) {
                                                'port_c_scope_11760: {
                                                    GB_AN = *(*CGlobals::natn
                                                        .offset(GA_AN as isize))
                                                    .offset(hB_AN as isize);
                                                    wanB = *CGlobals::WhatSpecies
                                                        .offset(GB_AN as isize);
                                                    'port_c_scope_11763: {
                                                        i = 0 as ::core::ffi::c_int;
                                                        while i < *CGlobals::Spe_Total_CNO
                                                            .offset(wanA as isize)
                                                        {
                                                            'port_c_scope_11767: {
                                                                'port_c_scope_11768: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(wanB as isize)
                                                                    {
                                                                        'port_c_scope_11772: {
                                                                            m = *MP.offset(GA_AN as isize) - 1 as ::core::ffi::c_int
                                                                                + i;
                                                                            l = *MP.offset(GB_AN as isize) - 1 as ::core::ffi::c_int
                                                                                + j;
                                                                            sum1
                                                                                += *(*acoes.offset(mu as isize)).offset(m as isize)
                                                                                    * *(*acoes.offset(nu as isize)).offset(l as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(hB_AN as isize))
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
                                                hB_AN += 1;
                                            }
                                        }
                                    }
                                    MA_AN += 1;
                                }
                            }
                            if mu == nu {
                                'port_c_scope_11710: {
                                    F3 += factor3 * (1.0f64 - sum1) * (1.0f64 - sum1);
                                }
                            } else {
                                'port_c_scope_11711: {
                                    F3 += factor3 * (0.0f64 - sum1) * (0.0f64 - sum1);
                                }
                            }
                            *(*overlap_wanniers.offset(mu as isize)).offset(nu as isize) = sum1;
                        }
                        nu += 1;
                    }
                }
            }
            mu += 1;
        }
    }
    'port_c_scope_11234: {
        gamma = 0 as ::core::ffi::c_int;
        while gamma < Nto {
            'port_c_scope_11385: {
                'port_c_scope_11386: {
                    MA_AN = 1 as ::core::ffi::c_int;
                    while MA_AN <= CGlobals::Matomnum {
                        'port_c_scope_11390: {
                            GA_AN = *CGlobals::M2G.offset(MA_AN as isize);
                            wanA = *CGlobals::WhatSpecies.offset(GA_AN as isize);
                            'port_c_scope_11393: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::Spe_Total_CNO.offset(wanA as isize) {
                                    'port_c_scope_11397: {
                                        sum3 = 0.0f64;
                                        'port_c_scope_11399: {
                                            nu = 0 as ::core::ffi::c_int;
                                            while nu < Nto {
                                                'port_c_scope_11439: {
                                                    sum2 = 0.0f64;
                                                    'port_c_scope_11441: {
                                                        hB_AN = 0 as ::core::ffi::c_int;
                                                        while hB_AN
                                                            <= *CGlobals::FNAN
                                                                .offset(GA_AN as isize)
                                                        {
                                                            'port_c_scope_11501: {
                                                                GB_AN = *(*CGlobals::natn
                                                                    .offset(GA_AN as isize))
                                                                .offset(hB_AN as isize);
                                                                wanB = *CGlobals::WhatSpecies
                                                                    .offset(GB_AN as isize);
                                                                'port_c_scope_11504: {
                                                                    j = 0 as ::core::ffi::c_int;
                                                                    while j
                                                                        < *CGlobals::Spe_Total_CNO
                                                                            .offset(wanB as isize)
                                                                    {
                                                                        'port_c_scope_11508: {
                                                                            m = *MP.offset(GA_AN as isize) - 1 as ::core::ffi::c_int
                                                                                + i;
                                                                            l = *MP.offset(GB_AN as isize) - 1 as ::core::ffi::c_int
                                                                                + j;
                                                                            sum2
                                                                                += *(*acoes.offset(nu as isize)).offset(l as isize)
                                                                                    * *(*(*(*(*CGlobals::OLP.offset(0 as ::core::ffi::c_int as isize))
                                                                                        .offset(MA_AN as isize))
                                                                                        .offset(hB_AN as isize))
                                                                                        .offset(i as isize))
                                                                                        .offset(j as isize);
                                                                        }
                                                                        j += 1;
                                                                    }
                                                                }
                                                            }
                                                            hB_AN += 1;
                                                        }
                                                    }
                                                    if gamma == nu {
                                                        'port_c_scope_11444: {
                                                            sum3 += 2.0f64
                                                                * (1.0f64
                                                                    - *(*overlap_wanniers
                                                                        .offset(gamma as isize))
                                                                    .offset(nu as isize))
                                                                * -sum2;
                                                        }
                                                    } else {
                                                        'port_c_scope_11445: {
                                                            sum3 += 2.0f64
                                                                * (0.0f64
                                                                    - *(*overlap_wanniers
                                                                        .offset(gamma as isize))
                                                                    .offset(nu as isize))
                                                                * -sum2;
                                                        }
                                                    }
                                                }
                                                nu += 1;
                                            }
                                        }
                                        l = *MP.offset(GA_AN as isize) - 1 as ::core::ffi::c_int
                                            + i;
                                        *gra.offset((gamma * dim + l) as isize) += factor3 * sum3;
                                    }
                                    i += 1;
                                }
                            }
                        }
                        MA_AN += 1;
                    }
                }
            }
            gamma += 1;
        }
    }
    norm = 0.0f64;
    'port_c_scope_11236: {
        gamma = 0 as ::core::ffi::c_int;
        while gamma < dim {
            'port_c_scope_11329: {
                'port_c_scope_11330: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_11334: {
                            norm += *gra.offset((gamma * dim + i) as isize)
                                * *gra.offset((gamma * dim + i) as isize);
                        }
                        i += 1;
                    }
                }
            }
            gamma += 1;
        }
    }
    norm = 0.0f64;
    'port_c_scope_11238: {
        gamma = 0 as ::core::ffi::c_int;
        while gamma < dim {
            'port_c_scope_11271: {
                'port_c_scope_11272: {
                    i = 0 as ::core::ffi::c_int;
                    while i < dim {
                        'port_c_scope_11276: {
                            norm += *gra.offset((gamma * dim + i) as isize)
                                * *gra.offset((gamma * dim + i) as isize);
                        }
                        i += 1;
                    }
                }
            }
            gamma += 1;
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
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, ompi_predefined_datatype_t, EXX_t, MPI_Comm, Type_DS_VNA,
        Type_Orbs_Grid, FILE,
    };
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
        pub(super) static mut ncn_onan3: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan2: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ncn_onan1: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Dis: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridZ_EH0: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridY_EH0: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut NE_KGrids2: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NE_KGrids3: *mut ::core::ffi::c_double;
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut Ep: *mut dcomplex;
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
        pub(super) static mut length_gtv: [::core::ffi::c_double; 4];
    }
    unsafe extern "C" {
        pub(super) static mut rgtv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut gtv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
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
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uch: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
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
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzs: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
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
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinS: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut NormRD: [::core::ffi::c_double; 5];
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
        pub(super) static mut X_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Z_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Y_Center_Coordinate: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Comp2Real: [[[dcomplex; 31]; 31]; 15];
    }
    unsafe extern "C" {
        pub(super) static mut RatScale: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempScale: [::core::ffi::c_double; 30];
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
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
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
        pub(super) static mut q1_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q3_GB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut q2_GB: ::core::ffi::c_double;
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
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartToFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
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
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut specified_system: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MO_Nkpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cluster_HOMO: [::core::ffi::c_int; 2];
    }
    unsafe extern "C" {
        pub(super) static mut ML_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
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
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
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
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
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
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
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
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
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
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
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
        pub(super) static mut HS_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut level_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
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
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ACnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SICnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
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
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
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
        pub(super) static mut bias_weight: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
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
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms_EachNum: *mut ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB1: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut COHP_CellB2: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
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
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut core_hole_state_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Core_Hole_Atom: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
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
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_DM_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_GA_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum_DM_Snd_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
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
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_CDMn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut F_Snd_Num_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut FNAN2_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGrid1: ::core::ffi::c_int;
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
        pub(super) static mut k3_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut k2_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s8_dftD: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut s6_dftD: ::core::ffi::c_double;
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
        pub(super) static mut nblk: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut desc_CWF3: [::core::ffi::c_int; 9];
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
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
    unsafe extern "C" {
        pub(super) static mut dim_SRS: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RhoPA: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SPA: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SRS: *mut *mut *mut ::core::ffi::c_double;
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
