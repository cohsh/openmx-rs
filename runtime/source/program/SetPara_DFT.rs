// Original source: source/SetPara_DFT.c.
// /**********************************************************************
//   SetPara_DFT.c:
//
//      SetPara_DFT.c is a subroutine to set several parameters which
//      are required in DFT calculations.
//
//   Log of SetPara_DFT.c:
//
//      22/Nov/2001  Released by T. Ozaki
//
// ***********************************************************************/
#![allow(clippy::missing_safety_doc)]
extern "C" {

    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn setvbuf(
        __stream: *mut FILE,
        __buf: *mut ::core::ffi::c_char,
        __modes: ::core::ffi::c_int,
        __n: size_t,
    ) -> ::core::ffi::c_int;
    fn fprintf(
        __stream: *mut FILE,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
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
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn pow(__x: ::core::ffi::c_double, __y: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn PhiF(
        R: ::core::ffi::c_double,
        phi0: *mut ::core::ffi::c_double,
        MRV: *mut ::core::ffi::c_double,
        Grid_Num: ::core::ffi::c_int,
    ) -> ::core::ffi::c_double;
    fn RadialF(
        Gensi: ::core::ffi::c_int,
        L: ::core::ffi::c_int,
        Mul: ::core::ffi::c_int,
        R: ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn KumoF(
        N: ::core::ffi::c_int,
        x: ::core::ffi::c_double,
        xv: *mut ::core::ffi::c_double,
        rv: *mut ::core::ffi::c_double,
        yv: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Coulomb_Interaction();
    fn Gauss_Legendre(
        n: ::core::ffi::c_int,
        x: *mut ::core::ffi::c_double,
        w: *mut ::core::ffi::c_double,
        ncof: *mut ::core::ffi::c_int,
        flag: *mut ::core::ffi::c_int,
    );
    fn FT_PAO();
    fn FT_NLP();
    fn FT_ProExpn_VNA();
    fn FT_VNA();
    fn FT_ProductPAO();
    fn fnjoint2(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
        name4: *mut ::core::ffi::c_char,
    );
    fn Allocate_Arrays(wherefrom: ::core::ffi::c_int);
    fn Cross_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
        c: *mut ::core::ffi::c_double,
    );
    fn Dot_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn Complex(re: ::core::ffi::c_double, im: ::core::ffi::c_double) -> dcomplex;
    #[link_name = "port_MPI_Comm_rank"]
    fn MPI_Comm_rank(comm: MPI_Comm, rank: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Comm_size"]
    fn MPI_Comm_size(comm: MPI_Comm, size: *mut ::core::ffi::c_int) -> ::core::ffi::c_int;
    fn MPI_Finalize() -> ::core::ffi::c_int;
    fn input_open(fname: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_close() -> ::core::ffi::c_int;
    fn input_logical(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        defval: ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_double(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_double,
        defval: ::core::ffi::c_double,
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
pub type EXX_t = EXX_Struct;
pub const _IOFBF: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
pub const EOF: ::core::ffi::c_int = -(1 as ::core::ffi::c_int);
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const YOUSO36: ::core::ffi::c_int = 14 as ::core::ffi::c_int;
pub const CoarseGL_Mesh: ::core::ffi::c_int = 150 as ::core::ffi::c_int;
pub const GL_Mesh: ::core::ffi::c_int = 300 as ::core::ffi::c_int;
pub const FineGL_Mesh: ::core::ffi::c_int = 1500 as ::core::ffi::c_int;
pub const fp_bsize: ::core::ffi::c_int = 2097152 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

#[no_mangle]
pub unsafe extern "C" fn SetPara_DFT() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut nf: ::core::ffi::c_int = 0;
    let mut fg: ::core::ffi::c_int = 0;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut MaxCutoffR: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_27579: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"                     PAO and VPS                       \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    fg = 1 as ::core::ffi::c_int;
    nf = CoarseGL_Mesh;
    Gauss_Legendre(
        CoarseGL_Mesh,
        &raw mut CGlobals::CoarseGL_Abscissae as *mut ::core::ffi::c_double,
        &raw mut CGlobals::CoarseGL_Weight as *mut ::core::ffi::c_double,
        &raw mut nf,
        &raw mut fg,
    );
    fg = 1 as ::core::ffi::c_int;
    nf = GL_Mesh;
    Gauss_Legendre(
        GL_Mesh,
        &raw mut CGlobals::GL_Abscissae as *mut ::core::ffi::c_double,
        &raw mut CGlobals::GL_Weight as *mut ::core::ffi::c_double,
        &raw mut nf,
        &raw mut fg,
    );
    fg = 1 as ::core::ffi::c_int;
    nf = FineGL_Mesh;
    Gauss_Legendre(
        FineGL_Mesh,
        &raw mut CGlobals::FineGL_Abscissae as *mut ::core::ffi::c_double,
        &raw mut CGlobals::FineGL_Weight as *mut ::core::ffi::c_double,
        &raw mut nf,
        &raw mut fg,
    );
    ReadPara_DFT();
    Check_InitDensity();
    Set_Atom_Weight();
    Set_Atom_Symbol();
    Set_Comp2Real();
    Set_BasisPara();
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
        && CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_15456: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"                  DFT+U Type and DC                    \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            if CGlobals::Hub_Type == 2 as ::core::ffi::c_int {
                'port_c_scope_15485: {
                    match CGlobals::dc_Type {
                        1 => {
                            printf(
                                b"     scf.DFTU.Type: 2 (General)   scf.dc.Type: sFLL     \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                        }
                        2 => {
                            printf(
                                b"     scf.DFTU.Type: 2 (General)   scf.dc.Type: sAMF     \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                        }
                        3 => {
                            printf(
                                b"     scf.DFTU.Type: 2 (General)   scf.dc.Type: cFLL     \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                        }
                        4 => {
                            printf(
                                b"     scf.DFTU.Type: 2 (General)   scf.dc.Type: cAMF     \n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            fflush(CGlobals::stdout);
                        }
                        _ => {}
                    }
                }
            }
            if CGlobals::Hub_Type == 1 as ::core::ffi::c_int {
                'port_c_scope_15467: {
                    printf(
                        b"             scf.DFTU.Type: 1 (Simplified)         \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
    {
        'port_c_scope_15442: {
            Coulomb_Interaction();
        }
    }
    if myid == Host_ID {
        output_structures();
    }
    if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_14148: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"*******************************************************\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"     Fourier transform of PAO and projectors of VNL    \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
            printf(
                b"*******************************************************\n\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fflush(CGlobals::stdout);
        }
    }
    FT_PAO();
    FT_NLP();
    if CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int {
        'port_c_scope_14124: {
            FT_ProExpn_VNA();
            FT_VNA();
            FT_ProductPAO();
        }
    }
    if (CGlobals::Solver == 2 as ::core::ffi::c_int
        || CGlobals::Solver == 3 as ::core::ffi::c_int
        || CGlobals::Solver == 7 as ::core::ffi::c_int)
        && CGlobals::MO_fileout == 1 as ::core::ffi::c_int
    {
        'port_c_scope_13685: {
            CGlobals::HOMOs_Coef = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut *mut *mut *mut dcomplex;
            'port_c_scope_13687: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13938: {
                        let fresh0 = &raw mut *CGlobals::HOMOs_Coef.offset(i as isize);
                        *fresh0 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut *mut *mut *mut dcomplex;
                        'port_c_scope_13940: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 2 as ::core::ffi::c_int {
                                'port_c_scope_13944: {
                                    let fresh1 = &raw mut *(*CGlobals::HOMOs_Coef
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh1 = malloc(
                                        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [31 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut dcomplex;
                                    'port_c_scope_13946: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::List_YOUSO
                                            [31 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_13950: {
                                                let fresh2 = &raw mut *(*(*CGlobals::HOMOs_Coef
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh2 = malloc(
                                                    (::core::mem::size_of::<*mut dcomplex>()
                                                        as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO
                                                                [1 as ::core::ffi::c_int as usize]
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut dcomplex;
                                                'port_c_scope_13952: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < CGlobals::List_YOUSO
                                                        [1 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_13956: {
                                                            let fresh3 =
                                                                &raw mut *(*(*(*CGlobals::HOMOs_Coef
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize);
                                                            *fresh3 = malloc(
                                                                (::core::mem::size_of::<dcomplex>()
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        CGlobals::List_YOUSO[7
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            as size_t,
                                                                    ),
                                                            )
                                                                as *mut dcomplex;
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
            CGlobals::LUMOs_Coef = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut *mut *mut *mut dcomplex;
            'port_c_scope_13689: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13769: {
                        let fresh4 = &raw mut *CGlobals::LUMOs_Coef.offset(i as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut dcomplex>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut *mut *mut *mut dcomplex;
                        'port_c_scope_13771: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 2 as ::core::ffi::c_int {
                                'port_c_scope_13775: {
                                    let fresh5 = &raw mut *(*CGlobals::LUMOs_Coef
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh5 = malloc(
                                        (::core::mem::size_of::<*mut *mut dcomplex>() as size_t)
                                            .wrapping_mul(
                                                CGlobals::List_YOUSO
                                                    [32 as ::core::ffi::c_int as usize]
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut *mut dcomplex;
                                    'port_c_scope_13777: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < CGlobals::List_YOUSO
                                            [32 as ::core::ffi::c_int as usize]
                                        {
                                            'port_c_scope_13781: {
                                                let fresh6 = &raw mut *(*(*CGlobals::LUMOs_Coef
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh6 = malloc(
                                                    (::core::mem::size_of::<*mut dcomplex>()
                                                        as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO
                                                                [1 as ::core::ffi::c_int as usize]
                                                                as size_t,
                                                        ),
                                                )
                                                    as *mut *mut dcomplex;
                                                'port_c_scope_13783: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < CGlobals::List_YOUSO
                                                        [1 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_13787: {
                                                            let fresh7 =
                                                                &raw mut *(*(*(*CGlobals::LUMOs_Coef
                                                                    .offset(i as isize))
                                                                .offset(j as isize))
                                                                .offset(k as isize))
                                                                .offset(l as isize);
                                                            *fresh7 = malloc(
                                                                (::core::mem::size_of::<dcomplex>()
                                                                    as size_t)
                                                                    .wrapping_mul(
                                                                        CGlobals::List_YOUSO[7
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                            as size_t,
                                                                    ),
                                                            )
                                                                as *mut dcomplex;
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
            CGlobals::Bulk_Num_HOMOs = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Bulk_Num_LUMOs = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_int;
            CGlobals::Bulk_HOMO = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_13693: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] {
                    'port_c_scope_13697: {
                        let fresh8 = &raw mut *CGlobals::Bulk_HOMO.offset(i as isize);
                        *fresh8 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(2 as size_t),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
        }
    }
    if CGlobals::Solver == 2 as ::core::ffi::c_int {
        'port_c_scope_13600: {
            j = 0 as ::core::ffi::c_int;
            'port_c_scope_13602: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_13648: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        j = j + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::Size_Total_Matrix = j;
            CGlobals::EV_S = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::Size_Total_Matrix + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            CGlobals::IEV_S = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    (CGlobals::Size_Total_Matrix + 1 as ::core::ffi::c_int) as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            CGlobals::alloc_first[9 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int
    {
        'port_c_scope_12712: {
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_12715: {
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
                    'port_c_scope_13134: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_13553: {
                                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                                j += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            }
                            i += 1;
                        }
                    }
                    CGlobals::CWF_Coef =
                        malloc(
                            (::core::mem::size_of::<
                                *mut *mut *mut *mut *mut *mut ::core::ffi::c_double,
                            >() as size_t)
                                .wrapping_mul(
                                    (CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t,
                                ),
                        )
                            as *mut *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                    'port_c_scope_13136: {
                        spin = 0 as ::core::ffi::c_int;
                        while spin < CGlobals::SpinP_switch + 1 as ::core::ffi::c_int {
                            'port_c_scope_13140: {
                                let fresh9 = &raw mut *CGlobals::CWF_Coef.offset(spin as isize);
                                *fresh9 = malloc(
                                    (::core::mem::size_of::<
                                        *mut *mut *mut *mut *mut ::core::ffi::c_double,
                                    >() as size_t)
                                        .wrapping_mul(CGlobals::CWF_fileout_Num as size_t),
                                )
                                    as *mut *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                'port_c_scope_13142: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < CGlobals::CWF_fileout_Num {
                                        'port_c_scope_13146: {
                                            if CGlobals::CWF_Guiding_Orbital
                                                == 1 as ::core::ffi::c_int
                                                || CGlobals::CWF_Guiding_Orbital
                                                    == 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_13439: {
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
                                                'port_c_scope_13442: {
                                                    gidx =
                                                        *CGlobals::CWF_file_MOs.offset(k as isize);
                                                    pnum = *CGlobals::Num_CWF_MOs_Group
                                                        .offset(gidx as isize);
                                                }
                                            }
                                            let fresh10 = &raw mut *(*CGlobals::CWF_Coef
                                                .offset(spin as isize))
                                            .offset(k as isize);
                                            *fresh10 = malloc(
                                                (::core::mem::size_of::<
                                                    *mut *mut *mut *mut ::core::ffi::c_double,
                                                >()
                                                    as size_t)
                                                    .wrapping_mul(pnum as size_t),
                                            )
                                                as *mut *mut *mut *mut *mut ::core::ffi::c_double;
                                            'port_c_scope_13149: {
                                                p = 0 as ::core::ffi::c_int;
                                                while p < pnum {
                                                    'port_c_scope_13153: {
                                                        let fresh11 =
                                                            &raw mut *(*(*CGlobals::CWF_Coef
                                                                .offset(spin as isize))
                                                            .offset(k as isize))
                                                            .offset(p as isize);
                                                        *fresh11 = malloc(
                                                            (::core::mem::size_of::<
                                                                *mut *mut *mut ::core::ffi::c_double,
                                                            >() as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::CWF_Plot_SuperCells[0 as ::core::ffi::c_int as usize]
                                                                        + 1 as ::core::ffi::c_int) as size_t,
                                                                ),
                                                        ) as *mut *mut *mut *mut ::core::ffi::c_double;
                                                        'port_c_scope_13155: {
                                                            l1 = 0 as ::core::ffi::c_int;
                                                            while l1
                                                                < 2 as ::core::ffi::c_int
                                                                    * CGlobals::CWF_Plot_SuperCells
                                                                        [0 as ::core::ffi::c_int
                                                                            as usize]
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_13159: {
                                                                    let fresh12 =
                                                                        &raw mut *(*(*(*CGlobals::CWF_Coef.offset(
                                                                            spin as isize,
                                                                        ))
                                                                        .offset(k as isize))
                                                                        .offset(p as isize))
                                                                        .offset(l1 as isize);
                                                                    *fresh12 = malloc(
                                                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                                                            as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize]
                                                                                    + 1 as ::core::ffi::c_int) as size_t,
                                                                            ),
                                                                    ) as *mut *mut *mut ::core::ffi::c_double;
                                                                    'port_c_scope_13161: {
                                                                        l2 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while l2
                                                                            < 2 as ::core::ffi::c_int
                                                                                * CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize]
                                                                                + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_13165: {
                                                                                let fresh13 = &raw mut *(*(*(*(*CGlobals::CWF_Coef
                                                                                    .offset(spin as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(l1 as isize))
                                                                                    .offset(l2 as isize);
                                                                                *fresh13 = malloc(
                                                                                    (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                                                                        as size_t)
                                                                                        .wrapping_mul(
                                                                                            (2 as ::core::ffi::c_int
                                                                                                * CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                                + 1 as ::core::ffi::c_int) as size_t,
                                                                                        ),
                                                                                ) as *mut *mut ::core::ffi::c_double;
                                                                                'port_c_scope_13167: {
                                                                                    l3 = 0 as ::core::ffi::c_int;
                                                                                    while l3
                                                                                        < 2 as ::core::ffi::c_int
                                                                                            * CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                            + 1 as ::core::ffi::c_int
                                                                                    {
                                                                                        'port_c_scope_13171: {
                                                                                            let fresh14 = &raw mut *(*(*(*(*(*CGlobals::CWF_Coef
                                                                                                .offset(spin as isize))
                                                                                                .offset(k as isize))
                                                                                                .offset(p as isize))
                                                                                                .offset(l1 as isize))
                                                                                                .offset(l2 as isize))
                                                                                                .offset(l3 as isize);
                                                                                            *fresh14 = malloc(
                                                                                                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                                                                    .wrapping_mul(j as size_t),
                                                                                            ) as *mut ::core::ffi::c_double;
                                                                                            'port_c_scope_13173: {
                                                                                                i = 0 as ::core::ffi::c_int;
                                                                                                while i < j {
                                                                                                    *(*(*(*(*(*(*CGlobals::CWF_Coef.offset(spin as isize))
                                                                                                        .offset(k as isize))
                                                                                                        .offset(p as isize))
                                                                                                        .offset(l1 as isize))
                                                                                                        .offset(l2 as isize))
                                                                                                        .offset(l3 as isize))
                                                                                                        .offset(i as isize) = 0.0f64;
                                                                                                    i += 1;
                                                                                                }
                                                                                            }
                                                                                        }
                                                                                        l3 += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            l2 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                l1 += 1;
                                                            }
                                                        }
                                                    }
                                                    p += 1;
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            spin += 1;
                        }
                    }
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_12718: {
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
                    'port_c_scope_12721: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_13098: {
                                wanA = *CGlobals::WhatSpecies.offset(i as isize);
                                j += *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                            }
                            i += 1;
                        }
                    }
                    CGlobals::CWF_Coef_NC = malloc(
                        (::core::mem::size_of::<*mut *mut *mut *mut *mut dcomplex>() as size_t)
                            .wrapping_mul(CGlobals::CWF_fileout_Num as size_t),
                    )
                        as *mut *mut *mut *mut *mut *mut dcomplex;
                    'port_c_scope_12723: {
                        k = 0 as ::core::ffi::c_int;
                        while k < CGlobals::CWF_fileout_Num {
                            'port_c_scope_12727: {
                                if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                                    || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                                {
                                    'port_c_scope_13011: {
                                        Gc_AN = *CGlobals::CWF_file_Atoms.offset(k as isize);
                                        wan1 = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                                        pnum = 2 as ::core::ffi::c_int
                                            * *CGlobals::CWF_Num_predefined.offset(wan1 as isize);
                                    }
                                } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                                    'port_c_scope_13014: {
                                        gidx = *CGlobals::CWF_file_MOs.offset(k as isize);
                                        pnum = *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                    }
                                }
                                let fresh15 = &raw mut *CGlobals::CWF_Coef_NC.offset(k as isize);
                                *fresh15 = malloc(
                                    (::core::mem::size_of::<*mut *mut *mut *mut dcomplex>()
                                        as size_t)
                                        .wrapping_mul(pnum as size_t),
                                )
                                    as *mut *mut *mut *mut *mut dcomplex;
                                'port_c_scope_12730: {
                                    p = 0 as ::core::ffi::c_int;
                                    while p < pnum {
                                        'port_c_scope_12734: {
                                            let fresh16 = &raw mut *(*CGlobals::CWF_Coef_NC
                                                .offset(k as isize))
                                            .offset(p as isize);
                                            *fresh16 = malloc(
                                                (::core::mem::size_of::<*mut *mut *mut dcomplex>()
                                                    as size_t)
                                                    .wrapping_mul(
                                                        (2 as ::core::ffi::c_int
                                                            * CGlobals::CWF_Plot_SuperCells
                                                                [0 as ::core::ffi::c_int as usize]
                                                            + 1 as ::core::ffi::c_int)
                                                            as size_t,
                                                    ),
                                            )
                                                as *mut *mut *mut *mut dcomplex;
                                            'port_c_scope_12736: {
                                                l1 = 0 as ::core::ffi::c_int;
                                                while l1
                                                    < 2 as ::core::ffi::c_int
                                                        * CGlobals::CWF_Plot_SuperCells
                                                            [0 as ::core::ffi::c_int as usize]
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_12740: {
                                                        let fresh17 =
                                                            &raw mut *(*(*CGlobals::CWF_Coef_NC
                                                                .offset(k as isize))
                                                            .offset(p as isize))
                                                            .offset(l1 as isize);
                                                        *fresh17 = malloc(
                                                            (::core::mem::size_of::<
                                                                *mut *mut dcomplex,
                                                            >(
                                                            )
                                                                as size_t)
                                                                .wrapping_mul(
                                                                    (2 as ::core::ffi::c_int
                                                                        * CGlobals::CWF_Plot_SuperCells[1
                                                                            as ::core::ffi::c_int
                                                                            as usize]
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as size_t,
                                                                ),
                                                        )
                                                            as *mut *mut *mut dcomplex;
                                                        'port_c_scope_12742: {
                                                            l2 = 0 as ::core::ffi::c_int;
                                                            while l2
                                                                < 2 as ::core::ffi::c_int
                                                                    * CGlobals::CWF_Plot_SuperCells
                                                                        [1 as ::core::ffi::c_int
                                                                            as usize]
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_12746: {
                                                                    let fresh18 =
                                                                        &raw mut *(*(*(*CGlobals::CWF_Coef_NC
                                                                            .offset(k as isize))
                                                                        .offset(p as isize))
                                                                        .offset(l1 as isize))
                                                                        .offset(l2 as isize);
                                                                    *fresh18 = malloc(
                                                                        (::core::mem::size_of::<*mut dcomplex>() as size_t)
                                                                            .wrapping_mul(
                                                                                (2 as ::core::ffi::c_int
                                                                                    * CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                    + 1 as ::core::ffi::c_int) as size_t,
                                                                            ),
                                                                    ) as *mut *mut dcomplex;
                                                                    'port_c_scope_12748: {
                                                                        l3 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while l3
                                                                            < 2 as ::core::ffi::c_int
                                                                                * CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                                                                                + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_12752: {
                                                                                let fresh19 = &raw mut *(*(*(*(*CGlobals::CWF_Coef_NC
                                                                                    .offset(k as isize))
                                                                                    .offset(p as isize))
                                                                                    .offset(l1 as isize))
                                                                                    .offset(l2 as isize))
                                                                                    .offset(l3 as isize);
                                                                                *fresh19 = malloc(
                                                                                    (::core::mem::size_of::<dcomplex>() as size_t)
                                                                                        .wrapping_mul(2 as size_t)
                                                                                        .wrapping_mul(j as size_t),
                                                                                ) as *mut dcomplex;
                                                                                'port_c_scope_12754: {
                                                                                    i = 0 as ::core::ffi::c_int;
                                                                                    while i < 2 as ::core::ffi::c_int * j {
                                                                                        *(*(*(*(*(*CGlobals::CWF_Coef_NC.offset(k as isize))
                                                                                            .offset(p as isize))
                                                                                            .offset(l1 as isize))
                                                                                            .offset(l2 as isize))
                                                                                            .offset(l3 as isize))
                                                                                            .offset(i as isize) = Complex(0.0f64, 0.0f64);
                                                                                        i += 1;
                                                                                    }
                                                                                }
                                                                            }
                                                                            l3 += 1;
                                                                        }
                                                                    }
                                                                }
                                                                l2 += 1;
                                                            }
                                                        }
                                                    }
                                                    l1 += 1;
                                                }
                                            }
                                        }
                                        p += 1;
                                    }
                                }
                            }
                            k += 1;
                        }
                    }
                }
            }
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Guiding_Orbital == 4 as ::core::ffi::c_int
    {
        'port_c_scope_12588: {
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_12591: {
                    let mut wan: ::core::ffi::c_int = 0;
                    let mut TZ: ::core::ffi::c_double = 0.0f64;
                    'port_c_scope_12647: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_12667: {
                                wan = *CGlobals::WhatSpecies.offset(i as isize);
                                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
                            }
                            i += 1;
                        }
                    }
                    TZ -= CGlobals::system_charge;
                    CGlobals::TNum_CWFs = (TZ / 2 as ::core::ffi::c_int as ::core::ffi::c_double)
                        as ::core::ffi::c_int;
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_12594: {
                    let mut wan: ::core::ffi::c_int = 0;
                    let mut TZ: ::core::ffi::c_double = 0.0f64;
                    'port_c_scope_12597: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_12614: {
                                wan = *CGlobals::WhatSpecies.offset(i as isize);
                                TZ += *CGlobals::Spe_Core_Charge.offset(wan as isize);
                            }
                            i += 1;
                        }
                    }
                    TZ -= CGlobals::system_charge;
                    CGlobals::TNum_CWFs = TZ as ::core::ffi::c_int;
                }
            }
        }
    }
    MaxCutoffR = 0.0f64;
    'port_c_scope_11658: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_12556: {
                if MaxCutoffR < *CGlobals::Spe_Atom_Cut1.offset(spe as isize) {
                    MaxCutoffR = *CGlobals::Spe_Atom_Cut1.offset(spe as isize);
                }
            }
            spe += 1;
        }
    }
    CGlobals::CellNN_flag = 1 as ::core::ffi::c_int;
    MaxCutoffR = MaxCutoffR * MaxCutoffR;
    if CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        < MaxCutoffR
    {
        CGlobals::CellNN_flag = 0 as ::core::ffi::c_int;
    }
    if CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        < MaxCutoffR
    {
        CGlobals::CellNN_flag = 0 as ::core::ffi::c_int;
    }
    if CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        * CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        + CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        + CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
            * CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        < MaxCutoffR
    {
        CGlobals::CellNN_flag = 0 as ::core::ffi::c_int;
    }
    if CGlobals::atomnum < 2000 as ::core::ffi::c_int {
        CGlobals::CellNN_flag = 0 as ::core::ffi::c_int;
    }
    if CGlobals::NBO_switch != 0 as ::core::ffi::c_int {
        'port_c_scope_11833: {
            j = 0 as ::core::ffi::c_int;
            'port_c_scope_11835: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_12315: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        j = j + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::Size_Total_Matrix = j;
            CGlobals::NHOs_Coef = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11838: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::SpinP_switch {
                    'port_c_scope_12157: {
                        let fresh20 = &raw mut *CGlobals::NHOs_Coef.offset(i as isize);
                        *fresh20 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Size_Total_Matrix as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12159: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Size_Total_Matrix {
                                'port_c_scope_12163: {
                                    let fresh21 = &raw mut *(*CGlobals::NHOs_Coef
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh21 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12165: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= CGlobals::atomnum {
                                            'port_c_scope_12169: {
                                                let fresh22 = &raw mut *(*(*CGlobals::NHOs_Coef
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh22 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_12171: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_12175: {
                                                            *(*(*(*CGlobals::NHOs_Coef
                                                                .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize) = 0.0f64;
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
            CGlobals::NBOs_Coef_b = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11840: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::SpinP_switch {
                    'port_c_scope_12003: {
                        let fresh23 = &raw mut *CGlobals::NBOs_Coef_b.offset(i as isize);
                        *fresh23 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Size_Total_Matrix as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_12005: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Size_Total_Matrix {
                                'port_c_scope_12009: {
                                    let fresh24 = &raw mut *(*CGlobals::NBOs_Coef_b
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh24 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_12011: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= CGlobals::atomnum {
                                            'port_c_scope_12015: {
                                                let fresh25 = &raw mut *(*(*CGlobals::NBOs_Coef_b
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh25 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_12017: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_12021: {
                                                            *(*(*(*CGlobals::NBOs_Coef_b
                                                                .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize) = 0.0f64;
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
            CGlobals::NBOs_Coef_a = malloc(
                (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::SpinP_switch + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_11842: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::SpinP_switch {
                    'port_c_scope_11846: {
                        let fresh26 = &raw mut *CGlobals::NBOs_Coef_a.offset(i as isize);
                        *fresh26 = malloc(
                            (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::Size_Total_Matrix as size_t),
                        )
                            as *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_11848: {
                            j = 0 as ::core::ffi::c_int;
                            while j < CGlobals::Size_Total_Matrix {
                                'port_c_scope_11852: {
                                    let fresh27 = &raw mut *(*CGlobals::NBOs_Coef_a
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh27 = malloc(
                                        (::core::mem::size_of::<*mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(
                                                (CGlobals::atomnum + 1 as ::core::ffi::c_int)
                                                    as size_t,
                                            ),
                                    )
                                        as *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_11854: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k <= CGlobals::atomnum {
                                            'port_c_scope_11858: {
                                                let fresh28 = &raw mut *(*(*CGlobals::NBOs_Coef_a
                                                    .offset(i as isize))
                                                .offset(j as isize))
                                                .offset(k as isize);
                                                *fresh28 = malloc(
                                                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                                        .wrapping_mul(
                                                            CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] as size_t,
                                                        ),
                                                ) as *mut ::core::ffi::c_double;
                                                'port_c_scope_11860: {
                                                    l = 0 as ::core::ffi::c_int;
                                                    while l < CGlobals::List_YOUSO
                                                        [7 as ::core::ffi::c_int as usize]
                                                    {
                                                        'port_c_scope_11864: {
                                                            *(*(*(*CGlobals::NBOs_Coef_a
                                                                .offset(i as isize))
                                                            .offset(j as isize))
                                                            .offset(k as isize))
                                                            .offset(l as isize) = 0.0f64;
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
    if CGlobals::empty_occupation_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_11728: {
            j = 0 as ::core::ffi::c_int;
            'port_c_scope_11730: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_11795: {
                        wanA = *CGlobals::WhatSpecies.offset(i as isize);
                        j = j + *CGlobals::Spe_Total_CNO.offset(wanA as isize);
                    }
                    i += 1;
                }
            }
            'port_c_scope_11731: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::empty_occupation_num {
                    'port_c_scope_11735: {
                        if *CGlobals::empty_occupation_orbital.offset(i as isize)
                            < 1 as ::core::ffi::c_int
                            || j < *CGlobals::empty_occupation_orbital.offset(i as isize)
                        {
                            'port_c_scope_11738: {
                                if CGlobals::MYID_MPI_COMM_WORLD == Host_ID {
                                    'port_c_scope_11752: {
                                        printf(
                                            b"invalid value for empty.occupation.orbitals\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                MPI_Finalize();
                                exit(0 as ::core::ffi::c_int);
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
    }
    if CGlobals::pop_anal_aow_flag != 0
        && (CGlobals::Solver == 2 as ::core::ffi::c_int
            || CGlobals::Solver == 3 as ::core::ffi::c_int)
    {
        'port_c_scope_11669: {
            MaxCutoffR = 0.0f64;
            'port_c_scope_11671: {
                spe = 0 as ::core::ffi::c_int;
                while spe < CGlobals::SpeciesNum {
                    'port_c_scope_11683: {
                        if MaxCutoffR < *CGlobals::Spe_Atom_Cut1.offset(spe as isize) {
                            MaxCutoffR = *CGlobals::Spe_Atom_Cut1.offset(spe as isize);
                        }
                    }
                    spe += 1;
                }
            }
            CGlobals::BCR = 4.0f64 * MaxCutoffR;
        }
    }
}
unsafe extern "C" fn ReadPara_DFT() {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut spe: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut tmp_remake_headfile: ::core::ffi::c_int = 0;
    let mut DirPAO: [::core::ffi::c_char; 500] = [0; 500];
    let mut DirVPS: [::core::ffi::c_char; 500] = [0; 500];
    let mut ExtPAO: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".pao\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut ExtVPS: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".vps\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut FN_PAO: [::core::ffi::c_char; 500] = [0; 500];
    let mut FN_VPS: [::core::ffi::c_char; 500] = [0; 500];
    let mut buf: [::core::ffi::c_char; 2097152] = [0; 2097152];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut TZ: ::core::ffi::c_double = 0.;
    let mut i: ::core::ffi::c_int = 0;
    let mut wanA: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    sprintf(
        &raw mut DirPAO as *mut ::core::ffi::c_char,
        b"%s/PAO/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFT_DATA_PATH as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut DirVPS as *mut ::core::ffi::c_char,
        b"%s/VPS/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFT_DATA_PATH as *mut ::core::ffi::c_char,
    );
    CGlobals::remake_headfile = 1 as ::core::ffi::c_int;
    'port_c_scope_20359: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_27393: {
                fnjoint2(
                    &raw mut DirPAO as *mut ::core::ffi::c_char,
                    *CGlobals::SpeBasisName.offset(spe as isize) as *mut ::core::ffi::c_char,
                    &raw mut ExtPAO as *mut ::core::ffi::c_char,
                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                );
                fp = fopen(
                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_27397: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        Read_PAO(spe, &raw mut FN_PAO as *mut ::core::ffi::c_char);
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_27398: {
                        printf(
                            b"Could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut FN_PAO as *mut ::core::ffi::c_char,
                        );
                        MPI_Finalize();
                        exit(0 as ::core::ffi::c_int);
                    }
                }
            }
            spe += 1;
        }
    }
    CGlobals::remake_headfile = 0 as ::core::ffi::c_int;
    Allocate_Arrays(6 as ::core::ffi::c_int);
    'port_c_scope_20362: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_26389: {
                fnjoint2(
                    &raw mut DirPAO as *mut ::core::ffi::c_char,
                    *CGlobals::SpeBasisName.offset(spe as isize) as *mut ::core::ffi::c_char,
                    &raw mut ExtPAO as *mut ::core::ffi::c_char,
                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                );
                fp = fopen(
                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_26393: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        Read_PAO(spe, &raw mut FN_PAO as *mut ::core::ffi::c_char);
                        fclose(fp);
                        if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                            && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                        {
                            'port_c_scope_26418: {
                                printf(
                                    b"<SetPara_DFT>  PAOs of species %s were normally found.\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    *CGlobals::SpeName.offset(spe as isize),
                                );
                            }
                        }
                    }
                } else {
                    'port_c_scope_26394: {
                        printf(
                            b"Could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut FN_PAO as *mut ::core::ffi::c_char,
                        );
                        MPI_Finalize();
                        exit(0 as ::core::ffi::c_int);
                    }
                }
            }
            spe += 1;
        }
    }
    CGlobals::remake_headfile = 1 as ::core::ffi::c_int;
    'port_c_scope_20364: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_26297: {
                fnjoint2(
                    &raw mut DirVPS as *mut ::core::ffi::c_char,
                    *CGlobals::SpeVPS.offset(spe as isize) as *mut ::core::ffi::c_char,
                    &raw mut ExtVPS as *mut ::core::ffi::c_char,
                    &raw mut FN_VPS as *mut ::core::ffi::c_char,
                );
                fp = fopen(
                    &raw mut FN_VPS as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_26301: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        Read_VPS(spe, &raw mut FN_VPS as *mut ::core::ffi::c_char);
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_26302: {
                        printf(
                            b"Could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut FN_VPS as *mut ::core::ffi::c_char,
                        );
                        MPI_Finalize();
                        exit(0 as ::core::ffi::c_int);
                    }
                }
            }
            spe += 1;
        }
    }
    CGlobals::remake_headfile = 0 as ::core::ffi::c_int;
    Allocate_Arrays(7 as ::core::ffi::c_int);
    'port_c_scope_20367: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::real_SpeciesNum {
            'port_c_scope_20455: {
                fnjoint2(
                    &raw mut DirVPS as *mut ::core::ffi::c_char,
                    *CGlobals::SpeVPS.offset(spe as isize) as *mut ::core::ffi::c_char,
                    &raw mut ExtVPS as *mut ::core::ffi::c_char,
                    &raw mut FN_VPS as *mut ::core::ffi::c_char,
                );
                fp = fopen(
                    &raw mut FN_VPS as *mut ::core::ffi::c_char,
                    b"r\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_20459: {
                        setvbuf(
                            fp,
                            &raw mut buf as *mut ::core::ffi::c_char,
                            _IOFBF,
                            fp_bsize as size_t,
                        );
                        Read_VPS(spe, &raw mut FN_VPS as *mut ::core::ffi::c_char);
                        fclose(fp);
                        if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                            && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                        {
                            'port_c_scope_20622: {
                                printf(
                                    b"<SetPara_DFT>  VPSs of species %s were normally found.\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    *CGlobals::SpeName.offset(spe as isize),
                                );
                            }
                        }
                        if *CGlobals::VPS_j_dependency.offset(spe as isize)
                            == 0 as ::core::ffi::c_int
                            && CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                            && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                        {
                            'port_c_scope_20486: {
                                printf(
                                    b"               %s.vps is l-dependent.\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *CGlobals::SpeVPS.offset(spe as isize),
                                );
                            }
                        } else if CGlobals::SO_switch == 1 as ::core::ffi::c_int
                            && *CGlobals::VPS_j_dependency.offset(spe as isize)
                                == 1 as ::core::ffi::c_int
                            && CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                            && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                        {
                            'port_c_scope_20489: {
                                printf(
                                    b"               %s.vps is j-dependent.\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    *CGlobals::SpeVPS.offset(spe as isize),
                                );
                            }
                        } else if CGlobals::SO_switch == 0 as ::core::ffi::c_int
                            && *CGlobals::VPS_j_dependency.offset(spe as isize)
                                == 1 as ::core::ffi::c_int
                        {
                            'port_c_scope_20492: {
                                if CGlobals::MYID_MPI_COMM_WORLD == Host_ID
                                    && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
                                {
                                    'port_c_scope_20503: {
                                        printf(
                                            b"               %s.vps is j-dependent.\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            *CGlobals::SpeVPS.offset(spe as isize),
                                        );
                                        printf(
                                            b"               In case of scf.SpinOrbit.Coupling=off,\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        printf(
                                            b"               j-dependent pseudo potentials are averaged by j-degeneracy,\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        printf(
                                            b"               which corresponds to a scalar relativistic treatment.\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                *CGlobals::VPS_j_dependency.offset(spe as isize) =
                                    0 as ::core::ffi::c_int;
                            }
                        }
                    }
                } else {
                    'port_c_scope_20460: {
                        printf(
                            b"Could not find %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut FN_VPS as *mut ::core::ffi::c_char,
                        );
                        MPI_Finalize();
                        exit(0 as ::core::ffi::c_int);
                    }
                }
            }
            spe += 1;
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_20431: {
            printf(
                b"<ReadPara_DFT>  YOUSO19=%2d YOUSO20=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize],
                CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize],
            );
        }
    }
    if CGlobals::SO_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_20371: {
            po = 0 as ::core::ffi::c_int;
            'port_c_scope_20373: {
                spe = 0 as ::core::ffi::c_int;
                while spe < CGlobals::real_SpeciesNum {
                    'port_c_scope_20401: {
                        if *CGlobals::VPS_j_dependency.offset(spe as isize)
                            == 1 as ::core::ffi::c_int
                        {
                            po = 1 as ::core::ffi::c_int;
                        }
                    }
                    spe += 1;
                }
            }
            if po == 0 as ::core::ffi::c_int {
                'port_c_scope_20376: {
                    printf(
                        b"               All VPSs are l-dependent.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"               scf.SpinOrbit.Coupling is changed to OFF.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    CGlobals::SO_switch = 0 as ::core::ffi::c_int;
                }
            }
        }
    }
}
unsafe extern "C" fn Read_PAO(mut spe: ::core::ffi::c_int, mut file: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut file1: [::core::ffi::c_char; 500] = [0; 500];
    let mut file2: [::core::ffi::c_char; 500] = [0; 500];
    let mut file3: [::core::ffi::c_char; 500] = [0; 500];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut dum: ::core::ffi::c_double = 0.;
    input_open(file);
    input_double(
        b"AtomSpecies\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dum,
        0.0f64,
    );
    if 1.0e-15f64 < dum && dum < 1.0f64 {
        *CGlobals::Spe_WhatAtom.offset(spe as isize) = 1 as ::core::ffi::c_int;
    } else {
        *CGlobals::Spe_WhatAtom.offset(spe as isize) = dum as ::core::ffi::c_int;
    }
    *CGlobals::dv_EH0.offset(spe as isize) = dum;
    input_int(
        b"grid.num.output\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) as *mut ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_27238: {
            printf(
                b"<Read_PAO>  spe=%2d  AtomNum=%2d\n\0" as *const u8 as *const ::core::ffi::c_char,
                spe,
                *CGlobals::Spe_WhatAtom.offset(spe as isize),
            );
            printf(
                b"<Read_PAO>  spe=%2d  Spe_Num_Mesh_PAO=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                spe,
                *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize),
            );
        }
    }
    if CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize]
        <= *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) + 2 as ::core::ffi::c_int
    {
        CGlobals::List_YOUSO[21 as ::core::ffi::c_int as usize] =
            *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) + 2 as ::core::ffi::c_int;
    }
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_27040: {
            fp =
                input_find(b"<valence.charge.density\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_27043: {
                    'port_c_scope_27044: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) {
                            'port_c_scope_27067: {
                                'port_c_scope_27068: {
                                    j = 0 as ::core::ffi::c_int;
                                    while j <= 2 as ::core::ffi::c_int {
                                        'port_c_scope_27072: {
                                            if fscanf(
                                                fp,
                                                b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                                                &raw mut dum,
                                            ) == EOF
                                            {
                                                'port_c_scope_27075: {
                                                    printf(
                                                        b"format error of valence.charge.density in %s\n\0"
                                                            as *const u8 as *const ::core::ffi::c_char,
                                                        file,
                                                    );
                                                    exit(0 as ::core::ffi::c_int);
                                                }
                                            } else {
                                                'port_c_scope_27076: {
                                                    if j == 0 as ::core::ffi::c_int {
                                                        *(*CGlobals::Spe_PAO_XV
                                                            .offset(spe as isize))
                                                        .offset(i as isize) = dum;
                                                    } else if j == 1 as ::core::ffi::c_int {
                                                        *(*CGlobals::Spe_PAO_RV
                                                            .offset(spe as isize))
                                                        .offset(i as isize) = dum;
                                                    } else if j == 2 as ::core::ffi::c_int {
                                                        'port_c_scope_27085: {
                                                            *(*CGlobals::Spe_Atomic_Den
                                                                .offset(spe as isize))
                                                            .offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = dum;
                                                            *(*CGlobals::Spe_Atomic_Den2
                                                                .offset(spe as isize))
                                                            .offset(
                                                                (i + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            ) = dum;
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
                    if input_last(
                        b"valence.charge.density>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_27047: {
                            printf(
                                b"Format error in valence.charge.density\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
        }
    }
    input_double(
        b"radial.cutoff.pao\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Spe_Atom_Cut1.offset(spe as isize) as *mut ::core::ffi::c_double,
        5.0f64,
    );
    input_int(
        b"PAO.Lmax\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Spe_PAO_LMAX.offset(spe as isize) as *mut ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"PAO.Mul\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Spe_PAO_Mul.offset(spe as isize) as *mut ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize]
        <= *CGlobals::Spe_PAO_LMAX.offset(spe as isize) + 1 as ::core::ffi::c_int
    {
        CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] =
            *CGlobals::Spe_PAO_LMAX.offset(spe as isize) + 1 as ::core::ffi::c_int;
    }
    if CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
        <= *CGlobals::Spe_PAO_Mul.offset(spe as isize)
    {
        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] =
            *CGlobals::Spe_PAO_Mul.offset(spe as isize);
    }
    if *CGlobals::Spe_PAO_LMAX.offset(spe as isize) < *CGlobals::Spe_MaxL_Basis.offset(spe as isize)
        && CGlobals::remake_headfile == 0 as ::core::ffi::c_int
    {
        'port_c_scope_26916: {
            printf(
                b"Not enough data for PAO (%s)\n\0" as *const u8 as *const ::core::ffi::c_char,
                file,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    'port_c_scope_26473: {
        L = 0 as ::core::ffi::c_int;
        while L <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
            'port_c_scope_26864: {
                if *CGlobals::Spe_PAO_Mul.offset(spe as isize)
                    < *(*CGlobals::Spe_Num_Basis.offset(spe as isize)).offset(L as isize)
                    && CGlobals::remake_headfile == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_26867: {
                        printf(
                            b"Not enough data for PAO (%s)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            file,
                        );
                        exit(0 as ::core::ffi::c_int);
                    }
                }
            }
            L += 1;
        }
    }
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_26655: {
            'port_c_scope_26656: {
                L = 0 as ::core::ffi::c_int;
                while L <= *CGlobals::Spe_PAO_LMAX.offset(spe as isize) {
                    'port_c_scope_26660: {
                        sprintf(
                            &raw mut file1 as *mut ::core::ffi::c_char,
                            b"<pseudo.atomic.orbitals.L=%i\0" as *const u8
                                as *const ::core::ffi::c_char,
                            L,
                        );
                        sprintf(
                            &raw mut file2 as *mut ::core::ffi::c_char,
                            b"pseudo.atomic.orbitals.L=%i>\0" as *const u8
                                as *const ::core::ffi::c_char,
                            L,
                        );
                        fp = input_find(&raw mut file1 as *mut ::core::ffi::c_char);
                        if !fp.is_null() {
                            'port_c_scope_26689: {
                                'port_c_scope_26690: {
                                    i = 0 as ::core::ffi::c_int;
                                    while i < *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) {
                                        'port_c_scope_26694: {
                                            'port_c_scope_26695: {
                                                j = 0 as ::core::ffi::c_int;
                                                while j
                                                    <= *CGlobals::Spe_PAO_Mul.offset(spe as isize)
                                                        + 1 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_26699: {
                                                        if fscanf(
                                                            fp,
                                                            b"%lf\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut dum,
                                                        ) == EOF
                                                        {
                                                            'port_c_scope_26702: {
                                                                printf(
                                                                    b"File error in pseudo.atomic.orbitals.L=%i\n\0"
                                                                        as *const u8 as *const ::core::ffi::c_char,
                                                                    L,
                                                                );
                                                            }
                                                        } else {
                                                            'port_c_scope_26703: {
                                                                if j == 0 as ::core::ffi::c_int {
                                                                    *(*CGlobals::Spe_PAO_XV
                                                                        .offset(spe as isize))
                                                                    .offset(i as isize) = dum;
                                                                } else if j
                                                                    == 1 as ::core::ffi::c_int
                                                                {
                                                                    *(*CGlobals::Spe_PAO_RV
                                                                        .offset(spe as isize))
                                                                    .offset(i as isize) = dum;
                                                                } else {
                                                                    *(*(*(*CGlobals::Spe_PAO_RWF
                                                                        .offset(spe as isize))
                                                                    .offset(L as isize))
                                                                    .offset(
                                                                        (j - 2
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ))
                                                                    .offset(i as isize) = dum;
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
                            }
                        }
                        if input_last(&raw mut file2 as *mut ::core::ffi::c_char) == 0 {
                            'port_c_scope_26666: {
                                printf(
                                    b"Format error in pseudo.atomic.orbitals.L=%i\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    L,
                                );
                                exit(0 as ::core::ffi::c_int);
                            }
                        }
                    }
                    L += 1;
                }
            }
        }
    }
    if CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int
        && spe == *CGlobals::WhatSpecies.offset(CGlobals::Core_Hole_Atom as isize)
    {
        'port_c_scope_26481: {
            let mut char1: [::core::ffi::c_char; 10] = [0; 10];
            let mut char2: [::core::ffi::c_char; 10] = [0; 10];
            let mut val: ::core::ffi::c_double = 0.;
            let mut L: ::core::ffi::c_int = 0;
            let mut l: ::core::ffi::c_int = 0;
            let mut mu: ::core::ffi::c_int = 0;
            let mut i: ::core::ffi::c_int = 0;
            let mut j: ::core::ffi::c_int = 0;
            if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"s\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                L = 0 as ::core::ffi::c_int;
            } else if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                L = 1 as ::core::ffi::c_int;
            } else if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"d\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                L = 2 as ::core::ffi::c_int;
            } else if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"f\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                L = 3 as ::core::ffi::c_int;
            }
            fp = input_find(b"Lmax=\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_26488: {
                    'port_c_scope_26489: {
                        l = 0 as ::core::ffi::c_int;
                        while l <= *CGlobals::Spe_PAO_LMAX.offset(spe as isize) {
                            'port_c_scope_26493: {
                                'port_c_scope_26494: {
                                    mu = 0 as ::core::ffi::c_int;
                                    while mu < *CGlobals::Spe_PAO_Mul.offset(spe as isize) {
                                        'port_c_scope_26498: {
                                            fscanf(
                                                fp,
                                                b"%s %s %d %d %lf\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut char1 as *mut ::core::ffi::c_char,
                                                &raw mut char2 as *mut ::core::ffi::c_char,
                                                &raw mut i,
                                                &raw mut j,
                                                &raw mut val,
                                            );
                                            if i == L && j == 0 as ::core::ffi::c_int {
                                                'port_c_scope_26502: {
                                                    CGlobals::core_hole_state_ev = val;
                                                }
                                            }
                                        }
                                        mu += 1;
                                    }
                                }
                            }
                            l += 1;
                        }
                    }
                }
            }
        }
    }
    input_close();
}
unsafe extern "C" fn Read_VPS(mut spe: ::core::ffi::c_int, mut file: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut m: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut t: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut ii: ::core::ffi::c_int = 0;
    let mut jj: ::core::ffi::c_int = 0;
    let mut NVPS: ::core::ffi::c_int = 0;
    let mut LVPS: ::core::ffi::c_int = 0;
    let mut tmp0: ::core::ffi::c_int = 0;
    let mut maxL: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut number_vps: ::core::ffi::c_int = 0;
    let mut local_part_vps: ::core::ffi::c_int = 0;
    let mut charge_pcc_calc: ::core::ffi::c_int = 0;
    let mut te: ::core::ffi::c_double = 0.;
    let mut ve: ::core::ffi::c_double = 0.;
    let mut VPS_Rcut: ::core::ffi::c_double = 0.;
    let mut dum: ::core::ffi::c_double = 0.;
    let mut dum0: ::core::ffi::c_double = 0.;
    let mut dum1: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut dumping: ::core::ffi::c_double = 0.;
    let mut VNA_width: ::core::ffi::c_double = 0.;
    let mut rmin: ::core::ffi::c_double = 0.;
    let mut rmax: ::core::ffi::c_double = 0.;
    let mut Sr: ::core::ffi::c_double = 0.;
    let mut Dr: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    let mut sum0: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut dif: ::core::ffi::c_double = 0.;
    let mut Vcore: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut TmpVNL: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut TmpMat: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut phi: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    let mut phi2: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut pe: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut charge_factor: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut i_vec: [::core::ffi::c_int; 20] = [0; 20];
    let mut s_vec: [*mut ::core::ffi::c_char; 20] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 20];
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_26079: {
            Vcore = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            TmpVNL = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(2 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_26082: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_26136: {
                        let fresh34 = &raw mut *TmpVNL.offset(i as isize);
                        *fresh34 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            TmpMat = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[37 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_26084: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[37 as ::core::ffi::c_int as usize] {
                    'port_c_scope_26088: {
                        let fresh35 = &raw mut *TmpMat.offset(i as isize);
                        *fresh35 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    CGlobals::List_YOUSO[37 as ::core::ffi::c_int as usize]
                                        as size_t,
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
        }
    }
    input_open(file);
    input_double(
        b"AtomSpecies\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut dum0,
        0.0f64,
    );
    if 1.0e-15f64 < dum0 && dum0 < 1.0f64 {
        tmp0 = 1 as ::core::ffi::c_int;
    } else {
        tmp0 = dum0 as ::core::ffi::c_int;
    }
    if *CGlobals::dv_EH0.offset(spe as isize) != dum0 && tmp0 != 0 as ::core::ffi::c_int {
        'port_c_scope_25932: {
            printf(
                b"Not the same atom in PAO and VPS for spe=%2d\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                spe,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else if *CGlobals::dv_EH0.offset(spe as isize) != dum0 && tmp0 == 0 as ::core::ffi::c_int {
        'port_c_scope_25935: {
            'port_c_scope_25936: {
                i = 0 as ::core::ffi::c_int;
                while i < *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) {
                    'port_c_scope_25957: {
                        *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize) = 0.0f64;
                        *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize) = 0.0f64;
                    }
                    i += 1;
                }
            }
            *CGlobals::Spe_WhatAtom.offset(spe as isize) = 0 as ::core::ffi::c_int;
            *CGlobals::dv_EH0.offset(spe as isize) =
                0 as ::core::ffi::c_int as ::core::ffi::c_double;
        }
    }
    input_double(
        b"total.electron\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut te,
        dum0,
    );
    input_double(
        b"valence.electron\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ve,
        0.0f64,
    );
    *CGlobals::Spe_Core_Charge.offset(spe as isize) = ve + dum0 - te;
    if CGlobals::Number_of_Electrons_Species_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_25842: {
            if *CGlobals::Spe_Core_Charge.offset(spe as isize) != 0.0f64 {
                charge_factor = *CGlobals::Number_of_Electrons_Species.offset(spe as isize)
                    / *CGlobals::Spe_Core_Charge.offset(spe as isize);
            } else {
                charge_factor = 1.0f64;
            }
            *CGlobals::Spe_Core_Charge.offset(spe as isize) =
                *CGlobals::Number_of_Electrons_Species.offset(spe as isize);
        }
    }
    input_int(
        b"grid.num.output\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) as *mut ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize]
        <= *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) + 2 as ::core::ffi::c_int
    {
        'port_c_scope_25800: {
            CGlobals::List_YOUSO[22 as ::core::ffi::c_int as usize] =
                *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) + 2 as ::core::ffi::c_int;
        }
    }
    input_logical(
        b"j.dependent.pseudo.potentials\0" as *const u8 as *const ::core::ffi::c_char,
        CGlobals::VPS_j_dependency.offset(spe as isize) as *mut ::core::ffi::c_int,
        0 as ::core::ffi::c_int,
    );
    fp = input_find(b"<project.energies\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_23886: {
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_25759: {
                    printf(
                        b"<Read_VPS>  VPS of %s was a format of ADPACK1.7\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *CGlobals::SpeVPS.offset(spe as isize),
                    );
                }
            }
            fscanf(
                fp,
                b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::Spe_Num_RVPS.offset(spe as isize) as *mut ::core::ffi::c_int,
            );
            t = 0 as ::core::ffi::c_int;
            maxL = 0 as ::core::ffi::c_int;
            'port_c_scope_24662: {
                i = 0 as ::core::ffi::c_int;
                while i < *CGlobals::Spe_Num_RVPS.offset(spe as isize) {
                    'port_c_scope_25469: {
                        if *CGlobals::VPS_j_dependency.offset(spe as isize)
                            == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_25526: {
                                fscanf(
                                    fp,
                                    b"%d %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut LVPS,
                                    &raw mut dum0,
                                );
                                if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
                                    'port_c_scope_25674: {
                                        *(*(*CGlobals::Spe_VNLE
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(spe as isize))
                                        .offset(i as isize) = dum0;
                                        *(*CGlobals::Spe_VPS_List.offset(spe as isize))
                                            .offset((i + 1 as ::core::ffi::c_int) as isize) = LVPS;
                                    }
                                }
                            }
                        } else if *CGlobals::VPS_j_dependency.offset(spe as isize)
                            == 1 as ::core::ffi::c_int
                        {
                            'port_c_scope_25529: {
                                fscanf(
                                    fp,
                                    b"%d %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut LVPS,
                                    &raw mut dum0,
                                    &raw mut dum1,
                                );
                                if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
                                    'port_c_scope_25533: {
                                        if CGlobals::SO_switch == 1 as ::core::ffi::c_int {
                                            'port_c_scope_25536: {
                                                *(*(*CGlobals::Spe_VNLE
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spe as isize))
                                                .offset(i as isize) = dum0;
                                                *(*(*CGlobals::Spe_VNLE
                                                    .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(spe as isize))
                                                .offset(i as isize) = dum1;
                                                *(*CGlobals::Spe_VPS_List.offset(spe as isize))
                                                    .offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ) = LVPS;
                                            }
                                        } else if CGlobals::SO_switch == 0 as ::core::ffi::c_int {
                                            'port_c_scope_25539: {
                                                *(*(*CGlobals::Spe_VNLE
                                                    .offset(0 as ::core::ffi::c_int as isize))
                                                .offset(spe as isize))
                                                .offset(i as isize) = ((LVPS
                                                    + 1 as ::core::ffi::c_int)
                                                    as ::core::ffi::c_double
                                                    * dum0
                                                    + LVPS as ::core::ffi::c_double * dum1)
                                                    / (2 as ::core::ffi::c_int * LVPS
                                                        + 1 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_double;
                                                *(*CGlobals::Spe_VPS_List.offset(spe as isize))
                                                    .offset(
                                                        (i + 1 as ::core::ffi::c_int) as isize,
                                                    ) = LVPS;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        t = t + 2 as ::core::ffi::c_int * LVPS + 1 as ::core::ffi::c_int;
                        if maxL < LVPS {
                            maxL = LVPS;
                        }
                        if 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                            && CGlobals::remake_headfile == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_25475: {
                                printf(
                                    b"<Read_VPS>  i=%2d  Spe_VPS_List=%2d\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    i,
                                    *(*CGlobals::Spe_VPS_List.offset(spe as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize),
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize) = t;
            if CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize] <= maxL {
                'port_c_scope_25440: {
                    CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize] =
                        maxL + 2 as ::core::ffi::c_int;
                }
            }
            if CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
                'port_c_scope_25425: {
                    CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize] =
                        2 as ::core::ffi::c_int;
                }
            }
            if CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize]
                <= *CGlobals::Spe_Num_RVPS.offset(spe as isize)
            {
                'port_c_scope_25398: {
                    CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] =
                        *CGlobals::Spe_Num_RVPS.offset(spe as isize) + 2 as ::core::ffi::c_int;
                }
            }
            if CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
                'port_c_scope_25383: {
                    CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] =
                        3 as ::core::ffi::c_int;
                }
            }
            if CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize]
                <= *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize)
            {
                'port_c_scope_25356: {
                    CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize] =
                        *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize) + 2 as ::core::ffi::c_int;
                }
            }
            if CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize] == 0 as ::core::ffi::c_int {
                'port_c_scope_25341: {
                    CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize] =
                        3 as ::core::ffi::c_int;
                }
            }
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_25308: {
                    printf(
                        b"<Read_VPS>  spe=%2d  Spe_Total_VPS_Pro=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spe,
                        *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize),
                    );
                    printf(
                        b"<Read_VPS>  spe=%2d  Spe_Num_RVPS=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spe,
                        *CGlobals::Spe_Num_RVPS.offset(spe as isize),
                    );
                }
            }
            if input_last(b"project.energies>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_25284: {
                    printf(
                        b"Format error for project.energies in %s\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        file,
                    );
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
                'port_c_scope_24674: {
                    fp = input_find(
                        b"<Pseudo.Potentials\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if !fp.is_null() {
                        'port_c_scope_24677: {
                            'port_c_scope_24678: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                    'port_c_scope_24705: {
                                        'port_c_scope_24706: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j
                                                <= (*CGlobals::VPS_j_dependency
                                                    .offset(spe as isize)
                                                    + 1 as ::core::ffi::c_int)
                                                    * *CGlobals::Spe_Num_RVPS.offset(spe as isize)
                                                    + 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_24994: {
                                                    if fscanf(
                                                        fp,
                                                        b"%lf\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut dum,
                                                    ) == EOF
                                                    {
                                                        'port_c_scope_24997: {
                                                            printf(
                                                                b"format error of Pseudo_Potentials in %s\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                file,
                                                            );
                                                            MPI_Finalize();
                                                            exit(0 as ::core::ffi::c_int);
                                                        }
                                                    } else {
                                                        'port_c_scope_24998: {
                                                            if j == 0 as ::core::ffi::c_int {
                                                                *(*CGlobals::Spe_VPS_XV
                                                                    .offset(spe as isize))
                                                                .offset(i as isize) = dum;
                                                            } else if j == 1 as ::core::ffi::c_int {
                                                                *(*CGlobals::Spe_VPS_RV
                                                                    .offset(spe as isize))
                                                                .offset(i as isize) = dum;
                                                            } else if j == 2 as ::core::ffi::c_int {
                                                                *Vcore.offset(i as isize) = dum;
                                                            } else {
                                                                'port_c_scope_25008: {
                                                                    if *CGlobals::VPS_j_dependency
                                                                        .offset(spe as isize)
                                                                        == 0 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_25011: {
                                                                            *(*(*(*CGlobals::Spe_VNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                .offset(spe as isize))
                                                                                .offset((j - 3 as ::core::ffi::c_int) as isize))
                                                                                .offset(i as isize) = dum;
                                                                        }
                                                                    } else if *CGlobals::VPS_j_dependency
                                                                        .offset(spe as isize)
                                                                        == 1 as ::core::ffi::c_int
                                                                    {
                                                                        'port_c_scope_25014: {
                                                                            if CGlobals::SO_switch == 1 as ::core::ffi::c_int {
                                                                                'port_c_scope_25017: {
                                                                                    if j % 2 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                                                                                        *(*(*(*CGlobals::Spe_VNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(spe as isize))
                                                                                            .offset(
                                                                                                ((j - 3 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ))
                                                                                            .offset(i as isize) = dum;
                                                                                    } else {
                                                                                        *(*(*(*CGlobals::Spe_VNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(spe as isize))
                                                                                            .offset(
                                                                                                ((j - 3 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ))
                                                                                            .offset(i as isize) = dum;
                                                                                    }
                                                                                }
                                                                            } else if CGlobals::SO_switch == 0 as ::core::ffi::c_int {
                                                                                'port_c_scope_25020: {
                                                                                    if j % 2 as ::core::ffi::c_int == 1 as ::core::ffi::c_int {
                                                                                        *(*TmpVNL.offset(0 as ::core::ffi::c_int as isize))
                                                                                            .offset(
                                                                                                ((j - 3 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ) = dum;
                                                                                    } else {
                                                                                        *(*TmpVNL.offset(1 as ::core::ffi::c_int as isize))
                                                                                            .offset(
                                                                                                ((j - 3 as ::core::ffi::c_int) / 2 as ::core::ffi::c_int)
                                                                                                    as isize,
                                                                                            ) = dum;
                                                                                    }
                                                                                }
                                                                            }
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                                j += 1;
                                            }
                                        }
                                        if *CGlobals::VPS_j_dependency.offset(spe as isize)
                                            == 1 as ::core::ffi::c_int
                                            && CGlobals::SO_factor_flag == 1 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_24815: {
                                                'port_c_scope_24816: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::Spe_Num_RVPS
                                                        .offset(spe as isize)
                                                    {
                                                        'port_c_scope_24820: {
                                                            LVPS = *(*CGlobals::Spe_VPS_List
                                                                .offset(spe as isize))
                                                            .offset(
                                                                (j + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            dum0 = *(*(*(*CGlobals::Spe_VNL
                                                                .offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(spe as isize))
                                                            .offset(j as isize))
                                                            .offset(i as isize);
                                                            dum1 = *(*(*(*CGlobals::Spe_VNL
                                                                .offset(
                                                                    1 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                            .offset(spe as isize))
                                                            .offset(j as isize))
                                                            .offset(i as isize);
                                                            sum = 0.5f64 * (dum0 + dum1);
                                                            dif = 0.5f64 * (dum0 - dum1);
                                                            *(*(*(*CGlobals::Spe_VNL.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(spe as isize))
                                                            .offset(j as isize))
                                                            .offset(i as isize) = sum
                                                                + *(*CGlobals::SO_factor
                                                                    .offset(spe as isize))
                                                                .offset(LVPS as isize)
                                                                    * dif;
                                                            *(*(*(*CGlobals::Spe_VNL.offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(spe as isize))
                                                            .offset(j as isize))
                                                            .offset(i as isize) = sum
                                                                - *(*CGlobals::SO_factor
                                                                    .offset(spe as isize))
                                                                .offset(LVPS as isize)
                                                                    * dif;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        }
                                        if *CGlobals::VPS_j_dependency.offset(spe as isize)
                                            == 1 as ::core::ffi::c_int
                                            && CGlobals::SO_switch == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_24710: {
                                                'port_c_scope_24711: {
                                                    j = 0 as ::core::ffi::c_int;
                                                    while j < *CGlobals::Spe_Num_RVPS
                                                        .offset(spe as isize)
                                                    {
                                                        'port_c_scope_24715: {
                                                            LVPS = *(*CGlobals::Spe_VPS_List
                                                                .offset(spe as isize))
                                                            .offset(
                                                                (j + 1 as ::core::ffi::c_int)
                                                                    as isize,
                                                            );
                                                            *(*(*(*CGlobals::Spe_VNL.offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                            .offset(spe as isize))
                                                            .offset(j as isize))
                                                            .offset(i as isize) = ((LVPS
                                                                + 1 as ::core::ffi::c_int)
                                                                as ::core::ffi::c_double
                                                                * *(*TmpVNL.offset(
                                                                    0 as ::core::ffi::c_int
                                                                        as isize,
                                                                ))
                                                                .offset(j as isize)
                                                                + LVPS as ::core::ffi::c_double
                                                                    * *(*TmpVNL.offset(
                                                                        1 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                    .offset(j as isize))
                                                                / (2 as ::core::ffi::c_int * LVPS
                                                                    + 1 as ::core::ffi::c_int)
                                                                    as ::core::ffi::c_double;
                                                        }
                                                        j += 1;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                    i += 1;
                                }
                            }
                            if input_last(
                                b"Pseudo.Potentials>\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                'port_c_scope_24681: {
                                    printf(
                                        b"Format error for Pseudo.Potentials\n\0" as *const u8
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
        }
    } else {
        'port_c_scope_23887: {
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_24641: {
                    printf(
                        b"<Read_VPS>  VPS of %s was a format of ADPACK1.1\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *CGlobals::SpeVPS.offset(spe as isize),
                    );
                }
            }
            input_int(
                b"number.vps\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut number_vps,
                0 as ::core::ffi::c_int,
            );
            input_int(
                b"local.part.vps\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut local_part_vps,
                0 as ::core::ffi::c_int,
            );
            if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                'port_c_scope_24550: {
                    printf(
                        b"<Read_VPS>  spe=%2d  AtomNum=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spe,
                        *CGlobals::Spe_WhatAtom.offset(spe as isize),
                    );
                    printf(
                        b"<Read_VPS>  spe=%2d  Spe_Core_Charge=%5.2f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spe,
                        *CGlobals::Spe_Core_Charge.offset(spe as isize),
                    );
                    printf(
                        b"<Read_VPS>  spe=%2d  Spe_Num_Mesh_VPS=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spe,
                        *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize),
                    );
                    printf(
                        b"<Read_VPS>  spe=%2d  number.vps=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spe,
                        number_vps,
                    );
                    printf(
                        b"<Read_VPS>  spe=%2d  local_part_vps=%2d\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        spe,
                        local_part_vps,
                    );
                }
            }
            fp = input_find(b"<pseudo.NandL\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_24193: {
                    k = 0 as ::core::ffi::c_int;
                    t = 0 as ::core::ffi::c_int;
                    maxL = 0 as ::core::ffi::c_int;
                    'port_c_scope_24197: {
                        i = 0 as ::core::ffi::c_int;
                        while i < number_vps {
                            'port_c_scope_24417: {
                                fscanf(
                                    fp,
                                    b"%d %d %d %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut NVPS,
                                    &raw mut LVPS,
                                    &raw mut VPS_Rcut,
                                );
                                if local_part_vps != i {
                                    'port_c_scope_24421: {
                                        k += 1;
                                        t = t
                                            + 2 as ::core::ffi::c_int * LVPS
                                            + 1 as ::core::ffi::c_int;
                                        if maxL < LVPS {
                                            maxL = LVPS;
                                        }
                                        if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
                                            'port_c_scope_24456: {
                                                *(*CGlobals::Spe_VPS_List.offset(spe as isize))
                                                    .offset(k as isize) = LVPS;
                                            }
                                        }
                                        if 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                                            && CGlobals::remake_headfile == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_24428: {
                                                printf(
                                                    b"<Read_VPS>  k=%2d  Spe_VPS_List=%2d\n\0"
                                                        as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    k,
                                                    *(*CGlobals::Spe_VPS_List.offset(spe as isize))
                                                        .offset(k as isize),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize) = t;
                    *CGlobals::Spe_Num_RVPS.offset(spe as isize) = k;
                    if CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize] <= maxL {
                        'port_c_scope_24378: {
                            CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize] =
                                maxL + 2 as ::core::ffi::c_int;
                        }
                    }
                    if CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize]
                        == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_24363: {
                            CGlobals::List_YOUSO[30 as ::core::ffi::c_int as usize] =
                                2 as ::core::ffi::c_int;
                        }
                    }
                    if CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize]
                        <= *CGlobals::Spe_Num_RVPS.offset(spe as isize)
                    {
                        'port_c_scope_24336: {
                            CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] =
                                *CGlobals::Spe_Num_RVPS.offset(spe as isize)
                                    + 2 as ::core::ffi::c_int;
                        }
                    }
                    if CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize]
                        == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_24321: {
                            CGlobals::List_YOUSO[19 as ::core::ffi::c_int as usize] =
                                3 as ::core::ffi::c_int;
                        }
                    }
                    if CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize]
                        <= *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize)
                    {
                        'port_c_scope_24294: {
                            CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize] =
                                *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize)
                                    + 2 as ::core::ffi::c_int;
                        }
                    }
                    if CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize]
                        == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_24279: {
                            CGlobals::List_YOUSO[20 as ::core::ffi::c_int as usize] =
                                3 as ::core::ffi::c_int;
                        }
                    }
                    if CGlobals::List_YOUSO[37 as ::core::ffi::c_int as usize]
                        == 0 as ::core::ffi::c_int
                    {
                        'port_c_scope_24264: {
                            CGlobals::List_YOUSO[37 as ::core::ffi::c_int as usize] =
                                2 as ::core::ffi::c_int;
                        }
                    }
                    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                        'port_c_scope_24231: {
                            printf(
                                b"<Read_VPS>  spe=%2d  Spe_Total_VPS_Pro=%2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                spe,
                                *CGlobals::Spe_Total_VPS_Pro.offset(spe as isize),
                            );
                            printf(
                                b"<Read_VPS>  spe=%2d  Spe_Num_RVPS=%2d\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                spe,
                                *CGlobals::Spe_Num_RVPS.offset(spe as isize),
                            );
                        }
                    }
                    if input_last(b"pseudo.NandL>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_24210: {
                            printf(
                                b"Format error for pseudo.NandL in %s\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                file,
                            );
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
                'port_c_scope_24074: {
                    if (0 as ::core::ffi::c_int) < *CGlobals::Spe_Num_RVPS.offset(spe as isize) {
                        'port_c_scope_24077: {
                            fp = input_find(
                                b"<projection.energies\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            if !fp.is_null() {
                                'port_c_scope_24080: {
                                    'port_c_scope_24081: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Num_RVPS.offset(spe as isize) {
                                            'port_c_scope_24107: {
                                                fscanf(
                                                    fp,
                                                    b"%d %lf\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut j,
                                                    (*(*CGlobals::Spe_VNLE
                                                        .offset(0 as ::core::ffi::c_int as isize))
                                                    .offset(spe as isize))
                                                    .offset(i as isize)
                                                        as *mut ::core::ffi::c_double,
                                                );
                                                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                                                {
                                                    'port_c_scope_24111: {
                                                        printf(
                                                            b"<Read_VPS>  i=%2d Spe_VNLE=%15.12f\n\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            j,
                                                            *(*(*CGlobals::Spe_VNLE.offset(0 as ::core::ffi::c_int as isize))
                                                                .offset(spe as isize))
                                                                .offset(i as isize),
                                                        );
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                    if input_last(
                                        b"projection.energies>\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    ) == 0
                                    {
                                        'port_c_scope_24084: {
                                            printf(
                                                b"Format error for projection.energies in %s\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                file,
                                            );
                                            exit(0 as ::core::ffi::c_int);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
                'port_c_scope_23896: {
                    fp = input_find(
                        b"<Pseudo.Potentials\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    if !fp.is_null() {
                        'port_c_scope_23899: {
                            'port_c_scope_23900: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                    'port_c_scope_23924: {
                                        'port_c_scope_23925: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j
                                                <= *CGlobals::Spe_Num_RVPS.offset(spe as isize)
                                                    + 2 as ::core::ffi::c_int
                                            {
                                                'port_c_scope_23929: {
                                                    if fscanf(
                                                        fp,
                                                        b"%lf\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut dum,
                                                    ) == EOF
                                                    {
                                                        'port_c_scope_23932: {
                                                            printf(
                                                                b"format error of Pseudo_Potentials in %s\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                file,
                                                            );
                                                            exit(0 as ::core::ffi::c_int);
                                                        }
                                                    } else {
                                                        'port_c_scope_23933: {
                                                            if j == 0 as ::core::ffi::c_int {
                                                                *(*CGlobals::Spe_VPS_XV
                                                                    .offset(spe as isize))
                                                                .offset(i as isize) = dum;
                                                            } else if j == 1 as ::core::ffi::c_int {
                                                                *(*CGlobals::Spe_VPS_RV
                                                                    .offset(spe as isize))
                                                                .offset(i as isize) = dum;
                                                            } else if j == 2 as ::core::ffi::c_int {
                                                                *Vcore.offset(i as isize) = dum;
                                                            } else {
                                                                *(*(*(*CGlobals::Spe_VNL
                                                                    .offset(
                                                                        0 as ::core::ffi::c_int
                                                                            as isize,
                                                                    ))
                                                                .offset(spe as isize))
                                                                .offset(
                                                                    (j - 3 as ::core::ffi::c_int)
                                                                        as isize,
                                                                ))
                                                                .offset(i as isize) = dum;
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
                            if input_last(
                                b"Pseudo.Potentials>\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                'port_c_scope_23903: {
                                    printf(
                                        b"Format error for Pseudo.Potentials\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_23602: {
            input_logical(
                b"charge.pcc.calc\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut charge_pcc_calc,
                0 as ::core::ffi::c_int,
            );
            'port_c_scope_23604: {
                i = 0 as ::core::ffi::c_int;
                while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) + 2 as ::core::ffi::c_int
                {
                    'port_c_scope_23838: {
                        *(*CGlobals::Spe_Atomic_PCC.offset(spe as isize)).offset(i as isize) =
                            0.0f64;
                    }
                    i += 1;
                }
            }
            if charge_pcc_calc == 1 as ::core::ffi::c_int {
                'port_c_scope_23607: {
                    fp = input_find(b"<density.PCC\0" as *const u8 as *const ::core::ffi::c_char);
                    if !fp.is_null() {
                        'port_c_scope_23691: {
                            'port_c_scope_23707: {
                                i = 0 as ::core::ffi::c_int;
                                while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                    'port_c_scope_23734: {
                                        'port_c_scope_23735: {
                                            j = 0 as ::core::ffi::c_int;
                                            while j <= 2 as ::core::ffi::c_int {
                                                'port_c_scope_23739: {
                                                    if fscanf(
                                                        fp,
                                                        b"%lf\0" as *const u8
                                                            as *const ::core::ffi::c_char,
                                                        &raw mut dum,
                                                    ) == EOF
                                                    {
                                                        'port_c_scope_23742: {
                                                            printf(
                                                                b"format error of charge.pcc.calc in %s\n\0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                file,
                                                            );
                                                            exit(0 as ::core::ffi::c_int);
                                                        }
                                                    } else {
                                                        'port_c_scope_23743: {
                                                            if j == 2 as ::core::ffi::c_int {
                                                                'port_c_scope_23746: {
                                                                    *(*CGlobals::Spe_Atomic_PCC
                                                                        .offset(spe as isize))
                                                                    .offset(
                                                                        (i + 1
                                                                            as ::core::ffi::c_int)
                                                                            as isize,
                                                                    ) = dum;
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
                            if input_last(
                                b"density.PCC>\0" as *const u8 as *const ::core::ffi::c_char,
                            ) == 0
                            {
                                'port_c_scope_23710: {
                                    printf(
                                        b"Format error for density.PCC\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                        }
                    } else {
                        'port_c_scope_23692: {
                            printf(
                                b"There is no data for PCC in %s\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                file,
                            );
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                    *(*CGlobals::Spe_Atomic_PCC.offset(spe as isize))
                        .offset(0 as ::core::ffi::c_int as isize) = 2.0f64
                        * *(*CGlobals::Spe_Atomic_PCC.offset(spe as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Spe_Atomic_PCC.offset(spe as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                    *(*CGlobals::Spe_Atomic_PCC.offset(spe as isize)).offset(
                        (*CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) + 1 as ::core::ffi::c_int)
                            as isize,
                    ) = 2.0f64
                        * *(*CGlobals::Spe_Atomic_PCC.offset(spe as isize))
                            .offset(*CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) as isize)
                        - *(*CGlobals::Spe_Atomic_PCC.offset(spe as isize)).offset(
                            (*CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize)
                                - 1 as ::core::ffi::c_int) as isize,
                        );
                }
            }
        }
    }
    input_close();
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_23206: {
            sum = 0.0f64;
            dx = *(*CGlobals::Spe_PAO_XV.offset(spe as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                - *(*CGlobals::Spe_PAO_XV.offset(spe as isize))
                    .offset(0 as ::core::ffi::c_int as isize);
            'port_c_scope_23209: {
                i = 0 as ::core::ffi::c_int;
                while i < *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) {
                    'port_c_scope_23523: {
                        sum += *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                            .offset((i + 1 as ::core::ffi::c_int) as isize)
                            * exp(3.0f64
                                * *(*CGlobals::Spe_PAO_XV.offset(spe as isize)).offset(i as isize));
                    }
                    i += 1;
                }
            }
            sum *= 4.0f64 * PI * dx;
            if *CGlobals::Spe_WhatAtom.offset(spe as isize) != 0 as ::core::ffi::c_int {
                'port_c_scope_23213: {
                    'port_c_scope_23214: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) {
                            'port_c_scope_23380: {
                                *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                                    .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                    *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize)
                                        * (*CGlobals::Spe_Core_Charge.offset(spe as isize) / sum);
                                *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize))
                                    .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                    *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize)
                                        * (*CGlobals::Spe_Core_Charge.offset(spe as isize) / sum)
                                        + KumoF(
                                            *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize),
                                            *(*CGlobals::Spe_PAO_XV.offset(spe as isize))
                                                .offset(i as isize),
                                            *CGlobals::Spe_VPS_XV.offset(spe as isize),
                                            *CGlobals::Spe_VPS_RV.offset(spe as isize),
                                            *CGlobals::Spe_Atomic_PCC.offset(spe as isize),
                                        );
                            }
                            i += 1;
                        }
                    }
                    *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                        .offset(0 as ::core::ffi::c_int as isize) = 2.0f64
                        * *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                    *(*CGlobals::Spe_Atomic_Den.offset(spe as isize)).offset(
                        (*CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) + 1 as ::core::ffi::c_int)
                            as isize,
                    ) = 2.0f64
                        * *(*CGlobals::Spe_Atomic_Den.offset(spe as isize))
                            .offset(*CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) as isize)
                        - *(*CGlobals::Spe_Atomic_Den.offset(spe as isize)).offset(
                            (*CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize)
                                - 1 as ::core::ffi::c_int) as isize,
                        );
                    *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize))
                        .offset(0 as ::core::ffi::c_int as isize) = 2.0f64
                        * *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize))
                            .offset(1 as ::core::ffi::c_int as isize)
                        - *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize))
                            .offset(2 as ::core::ffi::c_int as isize);
                    *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize)).offset(
                        (*CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) + 1 as ::core::ffi::c_int)
                            as isize,
                    ) = 2.0f64
                        * *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize))
                            .offset(*CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) as isize)
                        - *(*CGlobals::Spe_Atomic_Den2.offset(spe as isize)).offset(
                            (*CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize)
                                - 1 as ::core::ffi::c_int) as isize,
                        );
                }
            }
        }
    }
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_22419: {
            if CGlobals::Number_of_Electrons_Species_flag == 1 as ::core::ffi::c_int {
                'port_c_scope_23161: {
                    'port_c_scope_23162: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize)
                            + 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_23166: {
                                *Vcore.offset(i as isize) =
                                    charge_factor * *Vcore.offset(i as isize);
                            }
                            i += 1;
                        }
                    }
                }
            }
            'port_c_scope_22421: {
                i = 0 as ::core::ffi::c_int;
                while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                    'port_c_scope_22750: {
                        r = *(*CGlobals::Spe_VPS_RV.offset(spe as isize)).offset(i as isize);
                        if *CGlobals::Spe_WhatAtom.offset(spe as isize) == 0 as ::core::ffi::c_int {
                            *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                                .offset((i + 1 as ::core::ffi::c_int) as isize) = 0.0f64;
                        } else {
                            *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                                .offset((i + 1 as ::core::ffi::c_int) as isize) =
                                V_Hart_atom(spe, r);
                        }
                    }
                    i += 1;
                }
            }
            *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                .offset(0 as ::core::ffi::c_int as isize) = 2.0f64
                * *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                - *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
            *(*CGlobals::Spe_VH_Atom.offset(spe as isize)).offset(
                (*CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) + 1 as ::core::ffi::c_int)
                    as isize,
            ) = 2.0f64
                * *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                    .offset(*CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) as isize)
                - *(*CGlobals::Spe_VH_Atom.offset(spe as isize)).offset(
                    (*CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) - 1 as ::core::ffi::c_int)
                        as isize,
                );
            dum = 1000.0f64;
            'port_c_scope_22425: {
                i = 0 as ::core::ffi::c_int;
                while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                    'port_c_scope_22606: {
                        r = *(*CGlobals::Spe_VPS_RV.offset(spe as isize)).offset(i as isize);
                        dum1 = fabs(r - *CGlobals::Spe_Atom_Cut1.offset(spe as isize));
                        if dum1 < dum {
                            'port_c_scope_22611: {
                                dum = dum1;
                                ii = i;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if 1.0e-15f64 < *CGlobals::Spe_Core_Charge.offset(spe as isize) {
                'port_c_scope_22537: {
                    dum = -*Vcore.offset(ii as isize)
                        / *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                            .offset((ii + 1 as ::core::ffi::c_int) as isize);
                    'port_c_scope_22539: {
                        i = 0 as ::core::ffi::c_int;
                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize)
                            + 2 as ::core::ffi::c_int
                        {
                            'port_c_scope_22543: {
                                *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                                    .offset(i as isize) *= dum;
                            }
                            i += 1;
                        }
                    }
                }
            }
            'port_c_scope_22427: {
                i = 0 as ::core::ffi::c_int;
                while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                    'port_c_scope_22431: {
                        r = *(*CGlobals::Spe_VPS_RV.offset(spe as isize)).offset(i as isize);
                        dumping = 1.0f64
                            / (1.0f64
                                + exp(
                                    20.0f64 * (r - *CGlobals::Spe_Atom_Cut1.offset(spe as isize))
                                ));
                        if *CGlobals::Spe_WhatAtom.offset(spe as isize) == 0 as ::core::ffi::c_int {
                            *(*CGlobals::Spe_Vna.offset(spe as isize)).offset(i as isize) = 0.0f64;
                        } else {
                            *(*CGlobals::Spe_Vna.offset(spe as isize)).offset(i as isize) = dumping
                                * (*Vcore.offset(i as isize)
                                    + *(*CGlobals::Spe_VH_Atom.offset(spe as isize))
                                        .offset((i + 1 as ::core::ffi::c_int) as isize));
                        }
                    }
                    i += 1;
                }
            }
        }
    }
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int
        && CGlobals::ProExpn_VNA == 1 as ::core::ffi::c_int
    {
        'port_c_scope_20777: {
            phi = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_20779: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                    'port_c_scope_22364: {
                        let fresh36 = &raw mut *phi.offset(k as isize);
                        *fresh36 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(
                                    *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) as size_t
                                ),
                        ) as *mut ::core::ffi::c_double;
                    }
                    k += 1;
                }
            }
            phi2 = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(*CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) as size_t),
            ) as *mut ::core::ffi::c_double;
            pe = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(
                    CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] as size_t,
                ),
            ) as *mut ::core::ffi::c_double;
            'port_c_scope_20782: {
                L = 0 as ::core::ffi::c_int;
                while L <= CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize] {
                    'port_c_scope_20838: {
                        'port_c_scope_20839: {
                            m = 0 as ::core::ffi::c_int;
                            while m < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                                'port_c_scope_21972: {
                                    if L <= *CGlobals::Spe_PAO_LMAX.offset(spe as isize)
                                        && m < *CGlobals::Spe_PAO_Mul.offset(spe as isize)
                                    {
                                        'port_c_scope_21975: {
                                            'port_c_scope_22240: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Num_Mesh_VPS
                                                    .offset(spe as isize)
                                                {
                                                    'port_c_scope_22244: {
                                                        r = *(*CGlobals::Spe_VPS_RV
                                                            .offset(spe as isize))
                                                        .offset(i as isize);
                                                        *(*phi.offset(m as isize))
                                                            .offset(i as isize) =
                                                            RadialF(spe, L, m, r);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    } else if L <= *CGlobals::Spe_PAO_LMAX.offset(spe as isize) {
                                        'port_c_scope_21978: {
                                            'port_c_scope_22160: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Num_Mesh_VPS
                                                    .offset(spe as isize)
                                                {
                                                    'port_c_scope_22164: {
                                                        r = *(*CGlobals::Spe_VPS_RV
                                                            .offset(spe as isize))
                                                        .offset(i as isize);
                                                        *(*phi.offset(m as isize))
                                                            .offset(i as isize) = pow(
                                                            0.1f64
                                                                * *(*CGlobals::Spe_Vna
                                                                    .offset(spe as isize))
                                                                .offset(i as isize)
                                                                + 1.0e-13f64,
                                                            m as ::core::ffi::c_double,
                                                        ) * *(*phi
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ))
                                                        .offset(i as isize);
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    } else if m < *CGlobals::Spe_PAO_Mul.offset(spe as isize) {
                                        'port_c_scope_21981: {
                                            'port_c_scope_22079: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Num_Mesh_VPS
                                                    .offset(spe as isize)
                                                {
                                                    'port_c_scope_22083: {
                                                        r = *(*CGlobals::Spe_VPS_RV
                                                            .offset(spe as isize))
                                                        .offset(i as isize);
                                                        *(*phi.offset(m as isize))
                                                            .offset(i as isize) = RadialF(
                                                            spe,
                                                            *CGlobals::Spe_PAO_LMAX
                                                                .offset(spe as isize),
                                                            m,
                                                            r,
                                                        ) * pow(
                                                            r,
                                                            (L - *CGlobals::Spe_PAO_LMAX
                                                                .offset(spe as isize))
                                                                as ::core::ffi::c_double,
                                                        );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    } else {
                                        'port_c_scope_21982: {
                                            'port_c_scope_21983: {
                                                i = 0 as ::core::ffi::c_int;
                                                while i < *CGlobals::Spe_Num_Mesh_VPS
                                                    .offset(spe as isize)
                                                {
                                                    'port_c_scope_21987: {
                                                        r = *(*CGlobals::Spe_VPS_RV
                                                            .offset(spe as isize))
                                                        .offset(i as isize);
                                                        *(*phi.offset(m as isize))
                                                            .offset(i as isize) = RadialF(
                                                            spe,
                                                            *CGlobals::Spe_PAO_LMAX
                                                                .offset(spe as isize),
                                                            *CGlobals::Spe_PAO_Mul
                                                                .offset(spe as isize)
                                                                - 1 as ::core::ffi::c_int,
                                                            r,
                                                        ) * pow(
                                                            0.1f64
                                                                * *(*CGlobals::Spe_Vna
                                                                    .offset(spe as isize))
                                                                .offset(i as isize)
                                                                + 1.0e-13f64,
                                                            (m - *CGlobals::Spe_PAO_Mul
                                                                .offset(spe as isize)
                                                                + 1 as ::core::ffi::c_int)
                                                                as ::core::ffi::c_double,
                                                        );
                                                    }
                                                    i += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                m += 1;
                            }
                        }
                        'port_c_scope_20840: {
                            m = 0 as ::core::ffi::c_int;
                            while m < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                                'port_c_scope_21861: {
                                    dum0 = Int_phi0_phi1(
                                        *phi.offset(m as isize),
                                        *phi.offset(m as isize),
                                        *CGlobals::Spe_VPS_XV.offset(spe as isize),
                                        *CGlobals::Spe_VPS_RV.offset(spe as isize),
                                        *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize),
                                    );
                                    if 1.0e-17f64 < dum0 {
                                        dum0 = 1.0f64 / sqrt(dum0);
                                    } else {
                                        dum0 = 0.0f64;
                                    }
                                    'port_c_scope_21864: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                            'port_c_scope_21868: {
                                                *(*phi.offset(m as isize)).offset(i as isize) = dum0
                                                    * *(*phi.offset(m as isize)).offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                m += 1;
                            }
                        }
                        'port_c_scope_20841: {
                            i = 0 as ::core::ffi::c_int;
                            while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                'port_c_scope_21777: {
                                    *(*(*(*CGlobals::Projector_VNA.offset(spe as isize))
                                        .offset(L as isize))
                                    .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize) = *(*phi
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize);
                                    r = *(*CGlobals::Spe_VPS_RV.offset(spe as isize))
                                        .offset(i as isize);
                                    *phi2.offset(i as isize) = *(*phi
                                        .offset(0 as ::core::ffi::c_int as isize))
                                    .offset(i as isize)
                                        * *(*CGlobals::Spe_Vna.offset(spe as isize))
                                            .offset(i as isize);
                                }
                                i += 1;
                            }
                        }
                        dum0 = Int_phi0_phi1(
                            *(*(*CGlobals::Projector_VNA.offset(spe as isize)).offset(L as isize))
                                .offset(0 as ::core::ffi::c_int as isize),
                            phi2,
                            *CGlobals::Spe_VPS_XV.offset(spe as isize),
                            *CGlobals::Spe_VPS_RV.offset(spe as isize),
                            *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize),
                        );
                        if *CGlobals::Spe_WhatAtom.offset(spe as isize) == 0 as ::core::ffi::c_int {
                            'port_c_scope_21694: {
                                *pe.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                            }
                        } else if fabs(dum0) < 1.0e-15f64 {
                            'port_c_scope_21697: {
                                *pe.offset(0 as ::core::ffi::c_int as isize) = 0.0f64;
                            }
                        } else {
                            'port_c_scope_21698: {
                                *pe.offset(0 as ::core::ffi::c_int as isize) = 1.0f64 / dum0;
                            }
                        }
                        'port_c_scope_20844: {
                            m = 1 as ::core::ffi::c_int;
                            while m < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                                'port_c_scope_21279: {
                                    'port_c_scope_21280: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                            *(*(*(*CGlobals::Projector_VNA
                                                .offset(spe as isize))
                                            .offset(L as isize))
                                            .offset(m as isize))
                                            .offset(i as isize) = 0.0f64;
                                            i += 1;
                                        }
                                    }
                                    'port_c_scope_21281: {
                                        n = 0 as ::core::ffi::c_int;
                                        while n < m {
                                            'port_c_scope_21489: {
                                                'port_c_scope_21490: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Spe_Num_Mesh_VPS
                                                        .offset(spe as isize)
                                                    {
                                                        *phi2.offset(i as isize) = *(*phi
                                                            .offset(m as isize))
                                                        .offset(i as isize)
                                                            * *(*CGlobals::Spe_Vna
                                                                .offset(spe as isize))
                                                            .offset(i as isize);
                                                        i += 1;
                                                    }
                                                }
                                                dum0 = Int_phi0_phi1(
                                                    *(*(*CGlobals::Projector_VNA
                                                        .offset(spe as isize))
                                                    .offset(L as isize))
                                                    .offset(n as isize),
                                                    phi2,
                                                    *CGlobals::Spe_VPS_XV.offset(spe as isize),
                                                    *CGlobals::Spe_VPS_RV.offset(spe as isize),
                                                    *CGlobals::Spe_Num_Mesh_VPS
                                                        .offset(spe as isize),
                                                );
                                                'port_c_scope_21492: {
                                                    i = 0 as ::core::ffi::c_int;
                                                    while i < *CGlobals::Spe_Num_Mesh_VPS
                                                        .offset(spe as isize)
                                                    {
                                                        'port_c_scope_21496: {
                                                            *(*(*(*CGlobals::Projector_VNA
                                                                .offset(spe as isize))
                                                            .offset(L as isize))
                                                            .offset(m as isize))
                                                            .offset(i as isize) +=
                                                                *(*(*(*CGlobals::Projector_VNA
                                                                    .offset(spe as isize))
                                                                .offset(L as isize))
                                                                .offset(n as isize))
                                                                .offset(i as isize)
                                                                    * *pe.offset(n as isize)
                                                                    * dum0;
                                                        }
                                                        i += 1;
                                                    }
                                                }
                                            }
                                            n += 1;
                                        }
                                    }
                                    'port_c_scope_21282: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                            'port_c_scope_21425: {
                                                *(*(*(*CGlobals::Projector_VNA
                                                    .offset(spe as isize))
                                                .offset(L as isize))
                                                .offset(m as isize))
                                                .offset(i as isize) = *(*phi.offset(m as isize))
                                                    .offset(i as isize)
                                                    - *(*(*(*CGlobals::Projector_VNA
                                                        .offset(spe as isize))
                                                    .offset(L as isize))
                                                    .offset(m as isize))
                                                    .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    'port_c_scope_21283: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                            *phi2.offset(i as isize) =
                                                *(*(*(*CGlobals::Projector_VNA
                                                    .offset(spe as isize))
                                                .offset(L as isize))
                                                .offset(m as isize))
                                                .offset(i as isize)
                                                    * *(*CGlobals::Spe_Vna.offset(spe as isize))
                                                        .offset(i as isize);
                                            i += 1;
                                        }
                                    }
                                    dum0 = Int_phi0_phi1(
                                        *(*(*CGlobals::Projector_VNA.offset(spe as isize))
                                            .offset(L as isize))
                                        .offset(m as isize),
                                        phi2,
                                        *CGlobals::Spe_VPS_XV.offset(spe as isize),
                                        *CGlobals::Spe_VPS_RV.offset(spe as isize),
                                        *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize),
                                    );
                                    if *CGlobals::Spe_WhatAtom.offset(spe as isize)
                                        == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_21287: {
                                            *pe.offset(m as isize) = 0.0f64;
                                        }
                                    } else if fabs(dum0) < 1.0e-15f64 {
                                        'port_c_scope_21290: {
                                            *pe.offset(m as isize) = 0.0f64;
                                        }
                                    } else {
                                        'port_c_scope_21291: {
                                            *pe.offset(m as isize) = 1.0f64 / dum0;
                                        }
                                    }
                                }
                                m += 1;
                            }
                        }
                        'port_c_scope_20845: {
                            m = 0 as ::core::ffi::c_int;
                            while m < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                                'port_c_scope_20932: {
                                    dum0 = Int_phi0_phi1(
                                        *(*(*CGlobals::Projector_VNA.offset(spe as isize))
                                            .offset(L as isize))
                                        .offset(m as isize),
                                        *(*(*CGlobals::Projector_VNA.offset(spe as isize))
                                            .offset(L as isize))
                                        .offset(m as isize),
                                        *CGlobals::Spe_VPS_XV.offset(spe as isize),
                                        *CGlobals::Spe_VPS_RV.offset(spe as isize),
                                        *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize),
                                    );
                                    'port_c_scope_20934: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                            'port_c_scope_21019: {
                                                *(*(*(*CGlobals::Projector_VNA
                                                    .offset(spe as isize))
                                                .offset(L as isize))
                                                .offset(m as isize))
                                                .offset(i as isize) = dum0
                                                    * *(*(*(*CGlobals::Projector_VNA
                                                        .offset(spe as isize))
                                                    .offset(L as isize))
                                                    .offset(m as isize))
                                                    .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                    if *CGlobals::Spe_WhatAtom.offset(spe as isize)
                                        == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_20937: {
                                            *(*(*CGlobals::VNA_proj_ene.offset(spe as isize))
                                                .offset(L as isize))
                                            .offset(m as isize) = 0.0f64;
                                        }
                                    } else if fabs(dum0) < 1.0e-15f64 {
                                        'port_c_scope_20940: {
                                            *(*(*CGlobals::VNA_proj_ene.offset(spe as isize))
                                                .offset(L as isize))
                                            .offset(m as isize) = 0.0f64;
                                        }
                                    } else {
                                        'port_c_scope_20941: {
                                            *(*(*CGlobals::VNA_proj_ene.offset(spe as isize))
                                                .offset(L as isize))
                                            .offset(m as isize) =
                                                *pe.offset(m as isize) / (dum0 * dum0);
                                        }
                                    }
                                }
                                m += 1;
                            }
                        }
                        'port_c_scope_20846: {
                            m = 0 as ::core::ffi::c_int;
                            while m < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                                'port_c_scope_20850: {
                                    'port_c_scope_20851: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < *CGlobals::Spe_Num_Mesh_VPS.offset(spe as isize) {
                                            'port_c_scope_20855: {
                                                *(*(*(*CGlobals::Projector_VNA
                                                    .offset(spe as isize))
                                                .offset(L as isize))
                                                .offset(m as isize))
                                                .offset(i as isize) = *(*CGlobals::Spe_Vna
                                                    .offset(spe as isize))
                                                .offset(i as isize)
                                                    * *(*(*(*CGlobals::Projector_VNA
                                                        .offset(spe as isize))
                                                    .offset(L as isize))
                                                    .offset(m as isize))
                                                    .offset(i as isize);
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                m += 1;
                            }
                        }
                    }
                    L += 1;
                }
            }
            'port_c_scope_20783: {
                k = 0 as ::core::ffi::c_int;
                while k < CGlobals::List_YOUSO[34 as ::core::ffi::c_int as usize] {
                    'port_c_scope_20811: {
                        free(*phi.offset(k as isize) as *mut ::core::ffi::c_void);
                    }
                    k += 1;
                }
            }
            free(phi as *mut ::core::ffi::c_void);
            free(phi2 as *mut ::core::ffi::c_void);
            free(pe as *mut ::core::ffi::c_void);
        }
    }
    if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
        'port_c_scope_20697: {
            free(Vcore as *mut ::core::ffi::c_void);
            'port_c_scope_20699: {
                i = 0 as ::core::ffi::c_int;
                while i < 2 as ::core::ffi::c_int {
                    'port_c_scope_20747: {
                        free(*TmpVNL.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(TmpVNL as *mut ::core::ffi::c_void);
            'port_c_scope_20701: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::List_YOUSO[37 as ::core::ffi::c_int as usize] {
                    'port_c_scope_20713: {
                        free(*TmpMat.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(TmpMat as *mut ::core::ffi::c_void);
        }
    }
}
unsafe extern "C" fn Int_phi0_phi1(
    mut phi0: *mut ::core::ffi::c_double,
    mut phi1: *mut ::core::ffi::c_double,
    mut MXV: *mut ::core::ffi::c_double,
    mut MRV: *mut ::core::ffi::c_double,
    mut Grid_Num: ::core::ffi::c_int,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut rmin: ::core::ffi::c_double = 0.;
    let mut rmax: ::core::ffi::c_double = 0.;
    let mut Sr: ::core::ffi::c_double = 0.;
    let mut Dr: ::core::ffi::c_double = 0.;
    let mut r: ::core::ffi::c_double = 0.;
    let mut sum: ::core::ffi::c_double = 0.;
    rmin = *MRV.offset(0 as ::core::ffi::c_int as isize);
    rmax = *MRV.offset((Grid_Num - 1 as ::core::ffi::c_int) as isize);
    Sr = rmax + rmin;
    Dr = rmax - rmin;
    sum = 0.0f64;
    'port_c_scope_21140: {
        i = 0 as ::core::ffi::c_int;
        while i < GL_Mesh {
            'port_c_scope_21159: {
                r = 0.50f64 * (Dr * CGlobals::GL_Abscissae[i as usize] + Sr);
                sum += r
                    * r
                    * CGlobals::GL_Weight[i as usize]
                    * PhiF(r, phi0, MRV, Grid_Num)
                    * PhiF(r, phi1, MRV, Grid_Num);
            }
            i += 1;
        }
    }
    sum = 0.50f64 * Dr * sum;
    return sum;
}
unsafe extern "C" fn V_Hart_atom(
    mut spe: ::core::ffi::c_int,
    mut R: ::core::ffi::c_double,
) -> ::core::ffi::c_double {
    let mut i: ::core::ffi::c_int = 0;
    let mut xmin: ::core::ffi::c_double = 0.;
    let mut xmax: ::core::ffi::c_double = 0.;
    let mut Sx: ::core::ffi::c_double = 0.;
    let mut Dx: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut rp: ::core::ffi::c_double = 0.;
    let mut dx: ::core::ffi::c_double = 0.;
    let mut Inside: ::core::ffi::c_double = 0.;
    let mut Outside: ::core::ffi::c_double = 0.;
    let mut result: ::core::ffi::c_double = 0.;
    xmin = *(*CGlobals::Spe_PAO_XV.offset(spe as isize)).offset(0 as ::core::ffi::c_int as isize);
    xmax = log(R);
    Sx = xmax + xmin;
    Dx = xmax - xmin;
    Inside = 0.0f64;
    'port_c_scope_22778: {
        i = 0 as ::core::ffi::c_int;
        while i <= FineGL_Mesh - 1 as ::core::ffi::c_int {
            'port_c_scope_22982: {
                x = 0.50f64 * (Dx * CGlobals::FineGL_Abscissae[i as usize] + Sx);
                rp = exp(x);
                Inside = Inside
                    + KumoF(
                        *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize),
                        x,
                        *CGlobals::Spe_PAO_XV.offset(spe as isize),
                        *CGlobals::Spe_PAO_RV.offset(spe as isize),
                        *CGlobals::Spe_Atomic_Den.offset(spe as isize),
                    ) * CGlobals::FineGL_Weight[i as usize]
                        * rp
                        * rp
                        * rp;
            }
            i += 1;
        }
    }
    Inside = 0.50f64 * Dx * Inside;
    Inside = 4.0f64 * PI * Inside / R;
    xmin = log(R);
    xmax = *(*CGlobals::Spe_PAO_XV.offset(spe as isize)).offset(
        (*CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize) - 1 as ::core::ffi::c_int) as isize,
    );
    Sx = xmax + xmin;
    Dx = xmax - xmin;
    Outside = 0.0f64;
    'port_c_scope_22786: {
        i = 0 as ::core::ffi::c_int;
        while i <= FineGL_Mesh - 1 as ::core::ffi::c_int {
            'port_c_scope_22824: {
                x = 0.50f64 * (Dx * CGlobals::FineGL_Abscissae[i as usize] + Sx);
                rp = exp(x);
                Outside = Outside
                    + KumoF(
                        *CGlobals::Spe_Num_Mesh_PAO.offset(spe as isize),
                        x,
                        *CGlobals::Spe_PAO_XV.offset(spe as isize),
                        *CGlobals::Spe_PAO_RV.offset(spe as isize),
                        *CGlobals::Spe_Atomic_Den.offset(spe as isize),
                    ) * CGlobals::FineGL_Weight[i as usize]
                        * rp
                        * rp;
            }
            i += 1;
        }
    }
    Outside = 0.50f64 * Dx * Outside;
    Outside = 4.0f64 * PI * Outside;
    result = Inside + Outside;
    return result;
}
unsafe extern "C" fn Set_BasisPara() {
    let mut spe: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut L0: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut Mul0: ::core::ffi::c_int = 0;
    let mut M0: ::core::ffi::c_int = 0;
    let mut al: ::core::ffi::c_int = 0;
    let mut p: ::core::ffi::c_int = 0;
    let mut tmp_index: *mut *mut *mut ::core::ffi::c_int =
        ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_int>();
    tmp_index = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t).wrapping_mul(
            (CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int)
                as size_t,
        ),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_15614: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_16200: {
                let fresh29 = &raw mut *tmp_index.offset(i as isize);
                *fresh29 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t).wrapping_mul(
                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] as size_t,
                    ),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_16202: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_16206: {
                            let fresh30 =
                                &raw mut *(*tmp_index.offset(i as isize)).offset(j as isize);
                            *fresh30 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        (2 as ::core::ffi::c_int
                                            * (CGlobals::List_YOUSO
                                                [25 as ::core::ffi::c_int as usize]
                                                + 1 as ::core::ffi::c_int)
                                            + 1 as ::core::ffi::c_int)
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    CGlobals::Spe_Specified_Num = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut ::core::ffi::c_int;
    CGlobals::Spe_Trans_Orbital = malloc(
        (::core::mem::size_of::<*mut *mut ::core::ffi::c_int>() as size_t)
            .wrapping_mul(CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] as size_t),
    ) as *mut *mut *mut ::core::ffi::c_int;
    'port_c_scope_15617: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_15693: {
                if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                    'port_c_scope_16119: {
                        'port_c_scope_16120: {
                            L = 0 as ::core::ffi::c_int;
                            while L <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                                'port_c_scope_16124: {
                                    *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                        .offset(L as isize) = *(*CGlobals::Spe_Num_Basis
                                        .offset(spe as isize))
                                    .offset(L as isize);
                                }
                                L += 1;
                            }
                        }
                    }
                }
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_15696: {
                    L = 0 as ::core::ffi::c_int;
                    while L <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                        'port_c_scope_16081: {
                            num += *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                .offset(L as isize)
                                * (2 as ::core::ffi::c_int * L + 1 as ::core::ffi::c_int);
                        }
                        L += 1;
                    }
                }
                *CGlobals::Spe_Total_NO.offset(spe as isize) = num;
                if CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] <= num {
                    CGlobals::List_YOUSO[7 as ::core::ffi::c_int as usize] = num;
                }
                num = 0 as ::core::ffi::c_int;
                'port_c_scope_15700: {
                    L = 0 as ::core::ffi::c_int;
                    while L <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                        'port_c_scope_16016: {
                            num += *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                .offset(L as isize)
                                * (2 as ::core::ffi::c_int * L + 1 as ::core::ffi::c_int);
                        }
                        L += 1;
                    }
                }
                *CGlobals::Spe_Total_CNO.offset(spe as isize) = num;
                let fresh31 = &raw mut *CGlobals::Spe_Specified_Num.offset(spe as isize);
                *fresh31 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                        .wrapping_mul(*CGlobals::Spe_Total_NO.offset(spe as isize) as size_t),
                ) as *mut ::core::ffi::c_int;
                let fresh32 = &raw mut *CGlobals::Spe_Trans_Orbital.offset(spe as isize);
                *fresh32 = malloc(
                    (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                        .wrapping_mul(*CGlobals::Spe_Total_NO.offset(spe as isize) as size_t),
                ) as *mut *mut ::core::ffi::c_int;
                'port_c_scope_15704: {
                    i = 0 as ::core::ffi::c_int;
                    while i < *CGlobals::Spe_Total_NO.offset(spe as isize) {
                        'port_c_scope_15930: {
                            let fresh33 = &raw mut *(*CGlobals::Spe_Trans_Orbital
                                .offset(spe as isize))
                            .offset(i as isize);
                            *fresh33 = malloc(
                                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                    .wrapping_mul(
                                        CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize]
                                            as size_t,
                                    ),
                            ) as *mut ::core::ffi::c_int;
                        }
                        i += 1;
                    }
                }
                if CGlobals::remake_headfile == 0 as ::core::ffi::c_int {
                    'port_c_scope_15707: {
                        al = -(1 as ::core::ffi::c_int);
                        'port_c_scope_15709: {
                            L0 = 0 as ::core::ffi::c_int;
                            while L0 <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                                'port_c_scope_15851: {
                                    'port_c_scope_15852: {
                                        Mul0 = 0 as ::core::ffi::c_int;
                                        while Mul0
                                            < *(*CGlobals::Spe_Num_Basis.offset(spe as isize))
                                                .offset(L0 as isize)
                                        {
                                            'port_c_scope_15856: {
                                                'port_c_scope_15857: {
                                                    M0 = 0 as ::core::ffi::c_int;
                                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                        'port_c_scope_15861: {
                                                            al += 1;
                                                            *(*(*tmp_index.offset(L0 as isize))
                                                                .offset(Mul0 as isize))
                                                            .offset(M0 as isize) = al;
                                                        }
                                                        M0 += 1;
                                                    }
                                                }
                                            }
                                            Mul0 += 1;
                                        }
                                    }
                                }
                                L0 += 1;
                            }
                        }
                        al = -(1 as ::core::ffi::c_int);
                        'port_c_scope_15711: {
                            L0 = 0 as ::core::ffi::c_int;
                            while L0 <= *CGlobals::Spe_MaxL_Basis.offset(spe as isize) {
                                'port_c_scope_15715: {
                                    'port_c_scope_15716: {
                                        Mul0 = 0 as ::core::ffi::c_int;
                                        while Mul0
                                            < *(*CGlobals::Spe_Num_CBasis.offset(spe as isize))
                                                .offset(L0 as isize)
                                        {
                                            'port_c_scope_15720: {
                                                'port_c_scope_15721: {
                                                    M0 = 0 as ::core::ffi::c_int;
                                                    while M0 <= 2 as ::core::ffi::c_int * L0 {
                                                        'port_c_scope_15725: {
                                                            al += 1;
                                                            *(*CGlobals::Spe_Specified_Num
                                                                .offset(spe as isize))
                                                            .offset(al as isize) =
                                                                *(*CGlobals::Spe_Num_Basis
                                                                    .offset(spe as isize))
                                                                .offset(L0 as isize);
                                                            'port_c_scope_15728: {
                                                                p = 0 as ::core::ffi::c_int;
                                                                while p < *(*CGlobals::Spe_Specified_Num
                                                                    .offset(spe as isize))
                                                                .offset(al as isize)
                                                                {
                                                                    'port_c_scope_15732: {
                                                                        *(*(*CGlobals::Spe_Trans_Orbital
                                                                            .offset(
                                                                                spe as isize,
                                                                            ))
                                                                        .offset(al as isize))
                                                                        .offset(p as isize) =
                                                                            *(*(*tmp_index
                                                                                .offset(
                                                                                    L0 as isize,
                                                                                ))
                                                                            .offset(p as isize))
                                                                            .offset(M0 as isize);
                                                                    }
                                                                    p += 1;
                                                                }
                                                            }
                                                        }
                                                        M0 += 1;
                                                    }
                                                }
                                            }
                                            Mul0 += 1;
                                        }
                                    }
                                }
                                L0 += 1;
                            }
                        }
                    }
                }
            }
            spe += 1;
        }
    }
    'port_c_scope_15618: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::List_YOUSO[25 as ::core::ffi::c_int as usize] + 1 as ::core::ffi::c_int
        {
            'port_c_scope_15631: {
                'port_c_scope_15632: {
                    j = 0 as ::core::ffi::c_int;
                    while j < CGlobals::List_YOUSO[24 as ::core::ffi::c_int as usize] {
                        'port_c_scope_15648: {
                            free(*(*tmp_index.offset(i as isize)).offset(j as isize)
                                as *mut ::core::ffi::c_void);
                        }
                        j += 1;
                    }
                }
                free(*tmp_index.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(tmp_index as *mut ::core::ffi::c_void);
}
pub unsafe extern "C" fn Set_Comp2Real() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    CGlobals::Comp2Real[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(1.0f64, 0.0f64);
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(-1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(1.0f64, 0.0f64);
    CGlobals::Comp2Real[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(1.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, -1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(-1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(1.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [6 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(-1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [6 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [6 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [6 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = Complex(0.0f64, -1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [6 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [6 as ::core::ffi::c_int as usize] = Complex(-1.0f64 / sqrt(2.0f64), 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = Complex(0.0f64, 0.0f64);
    CGlobals::Comp2Real[3 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize]
        [6 as ::core::ffi::c_int as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
    'port_c_scope_16389: {
        L = 4 as ::core::ffi::c_int;
        while L <= YOUSO36 {
            'port_c_scope_16393: {
                'port_c_scope_16394: {
                    i = 0 as ::core::ffi::c_int;
                    while i < 2 as ::core::ffi::c_int * L + 1 as ::core::ffi::c_int {
                        'port_c_scope_16794: {
                            'port_c_scope_16795: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 2 as ::core::ffi::c_int * L + 1 as ::core::ffi::c_int {
                                    'port_c_scope_16799: {
                                        CGlobals::Comp2Real[L as usize][i as usize][j as usize] =
                                            Complex(0.0f64, 0.0f64);
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                CGlobals::Comp2Real[L as usize][0 as ::core::ffi::c_int as usize][L as usize] =
                    Complex(1.0f64, 0.0f64);
                j = -(1 as ::core::ffi::c_int);
                'port_c_scope_16397: {
                    i = 1 as ::core::ffi::c_int;
                    while i < L * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                        'port_c_scope_16681: {
                            j += 1;
                            CGlobals::Comp2Real[L as usize][i as usize][(L
                                - (2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int))
                                as usize] = Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
                            CGlobals::Comp2Real[L as usize][i as usize][(L
                                + (2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int))
                                as usize] = Complex(-1.0f64 / sqrt(2.0f64), 0.0f64);
                        }
                        i = i + 4 as ::core::ffi::c_int;
                    }
                }
                j = 0 as ::core::ffi::c_int;
                'port_c_scope_16399: {
                    i = 3 as ::core::ffi::c_int;
                    while i < L * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                        'port_c_scope_16594: {
                            j += 1;
                            CGlobals::Comp2Real[L as usize][i as usize]
                                [(L - 2 as ::core::ffi::c_int * j) as usize] =
                                Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
                            CGlobals::Comp2Real[L as usize][i as usize]
                                [(L + 2 as ::core::ffi::c_int * j) as usize] =
                                Complex(1.0f64 / sqrt(2.0f64), 0.0f64);
                        }
                        i = i + 4 as ::core::ffi::c_int;
                    }
                }
                j = -(1 as ::core::ffi::c_int);
                'port_c_scope_16401: {
                    i = 2 as ::core::ffi::c_int;
                    while i < L * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                        'port_c_scope_16500: {
                            j += 1;
                            CGlobals::Comp2Real[L as usize][i as usize][(L
                                - (2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int))
                                as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
                            CGlobals::Comp2Real[L as usize][i as usize][(L
                                + (2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int))
                                as usize] = Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
                        }
                        i = i + 4 as ::core::ffi::c_int;
                    }
                }
                j = 0 as ::core::ffi::c_int;
                'port_c_scope_16403: {
                    i = 4 as ::core::ffi::c_int;
                    while i < L * 2 as ::core::ffi::c_int + 1 as ::core::ffi::c_int {
                        'port_c_scope_16407: {
                            j += 1;
                            CGlobals::Comp2Real[L as usize][i as usize]
                                [(L - 2 as ::core::ffi::c_int * j) as usize] =
                                Complex(0.0f64, 1.0f64 / sqrt(2.0f64));
                            CGlobals::Comp2Real[L as usize][i as usize]
                                [(L + 2 as ::core::ffi::c_int * j) as usize] =
                                Complex(0.0f64, -1.0f64 / sqrt(2.0f64));
                        }
                        i = i + 4 as ::core::ffi::c_int;
                    }
                }
            }
            L += 1;
        }
    };
}
unsafe extern "C" fn Set_Atom_Weight() {
    CGlobals::Atom_Weight[0 as ::core::ffi::c_int as usize] = 1.00f64;
    CGlobals::Atom_Weight[1 as ::core::ffi::c_int as usize] = 1.00782503207f64;
    CGlobals::Atom_Weight[2 as ::core::ffi::c_int as usize] = 4.00260325415f64;
    CGlobals::Atom_Weight[3 as ::core::ffi::c_int as usize] = 7.01600455f64;
    CGlobals::Atom_Weight[4 as ::core::ffi::c_int as usize] = 9.0121822f64;
    CGlobals::Atom_Weight[5 as ::core::ffi::c_int as usize] = 11.0093054f64;
    CGlobals::Atom_Weight[6 as ::core::ffi::c_int as usize] = 12.00f64;
    CGlobals::Atom_Weight[7 as ::core::ffi::c_int as usize] = 14.0030740048f64;
    CGlobals::Atom_Weight[8 as ::core::ffi::c_int as usize] = 15.99491461956f64;
    CGlobals::Atom_Weight[9 as ::core::ffi::c_int as usize] = 18.99840322f64;
    CGlobals::Atom_Weight[10 as ::core::ffi::c_int as usize] = 19.9924401754f64;
    CGlobals::Atom_Weight[11 as ::core::ffi::c_int as usize] = 22.9897692809f64;
    CGlobals::Atom_Weight[12 as ::core::ffi::c_int as usize] = 23.9850417f64;
    CGlobals::Atom_Weight[13 as ::core::ffi::c_int as usize] = 26.98153863f64;
    CGlobals::Atom_Weight[14 as ::core::ffi::c_int as usize] = 27.9769265325f64;
    CGlobals::Atom_Weight[15 as ::core::ffi::c_int as usize] = 30.97376163f64;
    CGlobals::Atom_Weight[16 as ::core::ffi::c_int as usize] = 31.972071f64;
    CGlobals::Atom_Weight[17 as ::core::ffi::c_int as usize] = 34.96885268f64;
    CGlobals::Atom_Weight[18 as ::core::ffi::c_int as usize] = 39.9623831225f64;
    CGlobals::Atom_Weight[19 as ::core::ffi::c_int as usize] = 38.96370668f64;
    CGlobals::Atom_Weight[20 as ::core::ffi::c_int as usize] = 39.96259098f64;
    CGlobals::Atom_Weight[21 as ::core::ffi::c_int as usize] = 44.9559119f64;
    CGlobals::Atom_Weight[22 as ::core::ffi::c_int as usize] = 47.9479463f64;
    CGlobals::Atom_Weight[23 as ::core::ffi::c_int as usize] = 50.9439595f64;
    CGlobals::Atom_Weight[24 as ::core::ffi::c_int as usize] = 51.9405075f64;
    CGlobals::Atom_Weight[25 as ::core::ffi::c_int as usize] = 54.9380451f64;
    CGlobals::Atom_Weight[26 as ::core::ffi::c_int as usize] = 55.9349375f64;
    CGlobals::Atom_Weight[27 as ::core::ffi::c_int as usize] = 58.933195f64;
    CGlobals::Atom_Weight[28 as ::core::ffi::c_int as usize] = 57.9353429f64;
    CGlobals::Atom_Weight[29 as ::core::ffi::c_int as usize] = 62.9295975f64;
    CGlobals::Atom_Weight[30 as ::core::ffi::c_int as usize] = 63.9291422f64;
    CGlobals::Atom_Weight[31 as ::core::ffi::c_int as usize] = 68.9255736f64;
    CGlobals::Atom_Weight[32 as ::core::ffi::c_int as usize] = 73.9211778f64;
    CGlobals::Atom_Weight[33 as ::core::ffi::c_int as usize] = 74.9215965f64;
    CGlobals::Atom_Weight[34 as ::core::ffi::c_int as usize] = 79.9165213f64;
    CGlobals::Atom_Weight[35 as ::core::ffi::c_int as usize] = 78.9183371f64;
    CGlobals::Atom_Weight[36 as ::core::ffi::c_int as usize] = 83.911507f64;
    CGlobals::Atom_Weight[37 as ::core::ffi::c_int as usize] = 84.911789738f64;
    CGlobals::Atom_Weight[38 as ::core::ffi::c_int as usize] = 87.9056121f64;
    CGlobals::Atom_Weight[39 as ::core::ffi::c_int as usize] = 88.9058483f64;
    CGlobals::Atom_Weight[40 as ::core::ffi::c_int as usize] = 89.9047044f64;
    CGlobals::Atom_Weight[41 as ::core::ffi::c_int as usize] = 92.9063781f64;
    CGlobals::Atom_Weight[42 as ::core::ffi::c_int as usize] = 97.9054082f64;
    CGlobals::Atom_Weight[43 as ::core::ffi::c_int as usize] = 98.906254747f64;
    CGlobals::Atom_Weight[44 as ::core::ffi::c_int as usize] = 101.9043493f64;
    CGlobals::Atom_Weight[45 as ::core::ffi::c_int as usize] = 102.905504f64;
    CGlobals::Atom_Weight[46 as ::core::ffi::c_int as usize] = 105.903486f64;
    CGlobals::Atom_Weight[47 as ::core::ffi::c_int as usize] = 106.905097f64;
    CGlobals::Atom_Weight[48 as ::core::ffi::c_int as usize] = 113.9033585f64;
    CGlobals::Atom_Weight[49 as ::core::ffi::c_int as usize] = 114.903878f64;
    CGlobals::Atom_Weight[50 as ::core::ffi::c_int as usize] = 119.9021947f64;
    CGlobals::Atom_Weight[51 as ::core::ffi::c_int as usize] = 120.9038157f64;
    CGlobals::Atom_Weight[52 as ::core::ffi::c_int as usize] = 129.9062244f64;
    CGlobals::Atom_Weight[53 as ::core::ffi::c_int as usize] = 126.904473f64;
    CGlobals::Atom_Weight[54 as ::core::ffi::c_int as usize] = 131.9041535f64;
    CGlobals::Atom_Weight[55 as ::core::ffi::c_int as usize] = 132.905451933f64;
    CGlobals::Atom_Weight[56 as ::core::ffi::c_int as usize] = 137.9052472f64;
    CGlobals::Atom_Weight[57 as ::core::ffi::c_int as usize] = 138.9063533f64;
    CGlobals::Atom_Weight[58 as ::core::ffi::c_int as usize] = 139.9054387f64;
    CGlobals::Atom_Weight[59 as ::core::ffi::c_int as usize] = 140.9076528f64;
    CGlobals::Atom_Weight[60 as ::core::ffi::c_int as usize] = 143.910083f64;
    CGlobals::Atom_Weight[61 as ::core::ffi::c_int as usize] = 144.912749023f64;
    CGlobals::Atom_Weight[62 as ::core::ffi::c_int as usize] = 151.9197324f64;
    CGlobals::Atom_Weight[63 as ::core::ffi::c_int as usize] = 152.9212303f64;
    CGlobals::Atom_Weight[64 as ::core::ffi::c_int as usize] = 157.9241039f64;
    CGlobals::Atom_Weight[65 as ::core::ffi::c_int as usize] = 158.9253468f64;
    CGlobals::Atom_Weight[66 as ::core::ffi::c_int as usize] = 163.9291748f64;
    CGlobals::Atom_Weight[67 as ::core::ffi::c_int as usize] = 164.9303221f64;
    CGlobals::Atom_Weight[68 as ::core::ffi::c_int as usize] = 165.9302931f64;
    CGlobals::Atom_Weight[69 as ::core::ffi::c_int as usize] = 168.9342133f64;
    CGlobals::Atom_Weight[70 as ::core::ffi::c_int as usize] = 173.9388621f64;
    CGlobals::Atom_Weight[71 as ::core::ffi::c_int as usize] = 174.9407718f64;
    CGlobals::Atom_Weight[72 as ::core::ffi::c_int as usize] = 179.94655f64;
    CGlobals::Atom_Weight[73 as ::core::ffi::c_int as usize] = 180.9479958f64;
    CGlobals::Atom_Weight[74 as ::core::ffi::c_int as usize] = 183.9509312f64;
    CGlobals::Atom_Weight[75 as ::core::ffi::c_int as usize] = 186.9557531f64;
    CGlobals::Atom_Weight[76 as ::core::ffi::c_int as usize] = 191.9614807f64;
    CGlobals::Atom_Weight[77 as ::core::ffi::c_int as usize] = 192.9629264f64;
    CGlobals::Atom_Weight[78 as ::core::ffi::c_int as usize] = 197.967893f64;
    CGlobals::Atom_Weight[79 as ::core::ffi::c_int as usize] = 196.9665687f64;
    CGlobals::Atom_Weight[80 as ::core::ffi::c_int as usize] = 201.970643f64;
    CGlobals::Atom_Weight[81 as ::core::ffi::c_int as usize] = 204.9744275f64;
    CGlobals::Atom_Weight[82 as ::core::ffi::c_int as usize] = 207.9766521f64;
    CGlobals::Atom_Weight[83 as ::core::ffi::c_int as usize] = 208.9803987f64;
    CGlobals::Atom_Weight[84 as ::core::ffi::c_int as usize] = 209.982873673f64;
    CGlobals::Atom_Weight[85 as ::core::ffi::c_int as usize] = 209.987147710f64;
    CGlobals::Atom_Weight[86 as ::core::ffi::c_int as usize] = 222.017577738f64;
    CGlobals::Atom_Weight[87 as ::core::ffi::c_int as usize] = 223.019735857f64;
    CGlobals::Atom_Weight[88 as ::core::ffi::c_int as usize] = 226.025409823f64;
    CGlobals::Atom_Weight[89 as ::core::ffi::c_int as usize] = 227.027752127f64;
    CGlobals::Atom_Weight[90 as ::core::ffi::c_int as usize] = 232.0380553f64;
    CGlobals::Atom_Weight[91 as ::core::ffi::c_int as usize] = 231.035884f64;
    CGlobals::Atom_Weight[92 as ::core::ffi::c_int as usize] = 238.0507882f64;
    CGlobals::Atom_Weight[93 as ::core::ffi::c_int as usize] = 237.048173444f64;
    CGlobals::Atom_Weight[94 as ::core::ffi::c_int as usize] = 239.052163381f64;
    CGlobals::Atom_Weight[95 as ::core::ffi::c_int as usize] = 243.061381080f64;
    CGlobals::Atom_Weight[96 as ::core::ffi::c_int as usize] = 247.070353540f64;
    CGlobals::Atom_Weight[97 as ::core::ffi::c_int as usize] = 247.070307080f64;
    CGlobals::Atom_Weight[98 as ::core::ffi::c_int as usize] = 252.081625846f64;
    CGlobals::Atom_Weight[99 as ::core::ffi::c_int as usize] = 252.082978512f64;
    CGlobals::Atom_Weight[100 as ::core::ffi::c_int as usize] = 257.095104724f64;
    CGlobals::Atom_Weight[101 as ::core::ffi::c_int as usize] = 258.098431319f64;
    CGlobals::Atom_Weight[102 as ::core::ffi::c_int as usize] = 259.101031f64;
    CGlobals::Atom_Weight[103 as ::core::ffi::c_int as usize] = 262.109634f64;
}
unsafe extern "C" fn Set_Atom_Symbol() {
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"E\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"H\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"He\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Li\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Be\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"B\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(6 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"C\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(7 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"N\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"O\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(9 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"F\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(10 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ne\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(11 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Na\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(12 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Mg\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(13 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Al\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(14 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Si\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(15 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"P\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(16 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"S\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(17 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cl\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(18 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ar\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(19 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"K\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(20 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ca\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(21 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sc\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(22 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ti\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(23 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"V\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(24 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(25 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Mn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(26 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Fe\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(27 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Co\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(28 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ni\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(29 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(30 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Zn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(31 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ga\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(32 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ge\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(33 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"As\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(34 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Se\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(35 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Br\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(36 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Kr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(37 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Rb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(38 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(39 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Y\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(40 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Zr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(41 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Nb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(42 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Mo\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(43 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tc\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(44 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ru\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(45 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Rh\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(46 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(47 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ag\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(48 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(49 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"In\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(50 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(51 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(52 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Te\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(53 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"I\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(54 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Xe\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(55 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cs\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(56 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ba\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(57 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"La\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(58 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ce\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(59 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(60 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Nd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(61 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(62 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Sm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(63 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Eu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(64 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Gd\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(65 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(66 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Dy\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(67 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ho\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(68 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Er\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(69 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(70 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Yb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(71 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Lu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(72 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Hf\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(73 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ta\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(74 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"W\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(75 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Re\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(76 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Os\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(77 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ir\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(78 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pt\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(79 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Au\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(80 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Hg\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(81 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Tl\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(82 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pb\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(83 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Bi\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(84 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Po\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(85 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"At\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(86 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Rn\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(87 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Fr\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(88 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ra\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(89 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Ac\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(90 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Th\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(91 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pa\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(92 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"U\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(93 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Np\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(94 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Pu\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(95 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Am\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(96 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(97 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Bk\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(98 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Cf\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(99 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Es\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(100 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Fm\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(101 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Md\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(102 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"No\0" as *const u8 as *const ::core::ffi::c_char,
    );
    strcpy(
        &raw mut *(&raw mut CGlobals::Atom_Symbol as *mut [::core::ffi::c_char; 4])
            .offset(103 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"Lr\0" as *const u8 as *const ::core::ffi::c_char,
    );
}
unsafe extern "C" fn Check_InitDensity() {
    let mut ct_AN: ::core::ffi::c_int = 0;
    let mut cwan: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut wan: ::core::ffi::c_int = 0;
    let mut charge: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    po = 0 as ::core::ffi::c_int;
    'port_c_scope_20218: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_20280: {
                cwan = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                charge = *CGlobals::Spe_Core_Charge.offset(cwan as isize)
                    - (*CGlobals::InitN_USpin.offset(ct_AN as isize)
                        + *CGlobals::InitN_DSpin.offset(ct_AN as isize));
            }
            ct_AN += 1;
        }
    }
    if po != 0 as ::core::ffi::c_int {
        'port_c_scope_20263: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::Total_Num_Electrons = 0.0f64;
    'port_c_scope_20221: {
        ct_AN = 1 as ::core::ffi::c_int;
        while ct_AN <= CGlobals::atomnum {
            'port_c_scope_20230: {
                wan = *CGlobals::WhatSpecies.offset(ct_AN as isize);
                CGlobals::Total_Num_Electrons += *CGlobals::Spe_Core_Charge.offset(wan as isize);
            }
            ct_AN += 1;
        }
    }
    CGlobals::Total_Num_Electrons -= CGlobals::system_charge;
}
unsafe extern "C" fn Inverse(
    mut n: ::core::ffi::c_int,
    mut a: *mut *mut ::core::ffi::c_double,
    mut ia: *mut *mut ::core::ffi::c_double,
) {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut w: ::core::ffi::c_double = 0.;
    let mut x: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut y: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut da: *mut *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<*mut ::core::ffi::c_double>();
    n3 = n + 3 as ::core::ffi::c_int;
    x = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n3 as size_t),
    ) as *mut ::core::ffi::c_double;
    y = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(n3 as size_t),
    ) as *mut ::core::ffi::c_double;
    da = malloc(
        (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t).wrapping_mul(n3 as size_t),
    ) as *mut *mut ::core::ffi::c_double;
    'port_c_scope_28686: {
        i = 0 as ::core::ffi::c_int;
        while i < n3 {
            'port_c_scope_29221: {
                let fresh37 = &raw mut *da.offset(i as isize);
                *fresh37 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(n3 as size_t),
                ) as *mut ::core::ffi::c_double;
            }
            i += 1;
        }
    }
    if n == -(1 as ::core::ffi::c_int) {
        'port_c_scope_28739: {
            'port_c_scope_29176: {
                i = 0 as ::core::ffi::c_int;
                while i < n3 {
                    'port_c_scope_29180: {
                        'port_c_scope_29181: {
                            j = 0 as ::core::ffi::c_int;
                            while j < n3 {
                                'port_c_scope_29185: {
                                    *(*a.offset(i as isize)).offset(j as isize) = 0.0f64;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
    } else {
        'port_c_scope_28740: {
            'port_c_scope_28741: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_29133: {
                        'port_c_scope_29134: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_29138: {
                                    *(*da.offset(i as isize)).offset(j as isize) =
                                        *(*a.offset(i as isize)).offset(j as isize);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            'port_c_scope_28742: {
                k = 0 as ::core::ffi::c_int;
                while k <= n - 1 as ::core::ffi::c_int {
                    'port_c_scope_29004: {
                        w = 1.0f64 / *(*a.offset(k as isize)).offset(k as isize);
                        'port_c_scope_29006: {
                            i = k + 1 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_29010: {
                                    *(*a.offset(i as isize)).offset(k as isize) =
                                        w * *(*a.offset(i as isize)).offset(k as isize);
                                    'port_c_scope_29012: {
                                        j = k + 1 as ::core::ffi::c_int;
                                        while j <= n {
                                            'port_c_scope_29016: {
                                                *(*a.offset(i as isize)).offset(j as isize) = *(*a
                                                    .offset(i as isize))
                                                .offset(j as isize)
                                                    - *(*a.offset(i as isize)).offset(k as isize)
                                                        * *(*a.offset(k as isize))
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
                    k += 1;
                }
            }
            'port_c_scope_28743: {
                k = 0 as ::core::ffi::c_int;
                while k <= n {
                    'port_c_scope_28795: {
                        'port_c_scope_28796: {
                            i = 0 as ::core::ffi::c_int;
                            while i <= n {
                                'port_c_scope_28916: {
                                    if i == k {
                                        *y.offset(i as isize) = 1.0f64;
                                    } else {
                                        *y.offset(i as isize) = 0.0f64;
                                    }
                                    'port_c_scope_28918: {
                                        j = 0 as ::core::ffi::c_int;
                                        while j <= i - 1 as ::core::ffi::c_int {
                                            'port_c_scope_28922: {
                                                *y.offset(i as isize) = *y.offset(i as isize)
                                                    - *(*a.offset(i as isize)).offset(j as isize)
                                                        * *y.offset(j as isize);
                                            }
                                            j += 1;
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        'port_c_scope_28797: {
                            i = n;
                            while 0 as ::core::ffi::c_int <= i {
                                'port_c_scope_28801: {
                                    *x.offset(i as isize) = *y.offset(i as isize);
                                    'port_c_scope_28803: {
                                        j = n;
                                        while i + 1 as ::core::ffi::c_int <= j {
                                            'port_c_scope_28849: {
                                                *x.offset(i as isize) = *x.offset(i as isize)
                                                    - *(*a.offset(i as isize)).offset(j as isize)
                                                        * *x.offset(j as isize);
                                            }
                                            j -= 1;
                                        }
                                    }
                                    *x.offset(i as isize) = *x.offset(i as isize)
                                        / *(*a.offset(i as isize)).offset(i as isize);
                                    *(*ia.offset(i as isize)).offset(k as isize) =
                                        *x.offset(i as isize);
                                }
                                i -= 1;
                            }
                        }
                    }
                    k += 1;
                }
            }
            'port_c_scope_28744: {
                i = 0 as ::core::ffi::c_int;
                while i <= n {
                    'port_c_scope_28748: {
                        'port_c_scope_28749: {
                            j = 0 as ::core::ffi::c_int;
                            while j <= n {
                                'port_c_scope_28753: {
                                    *(*a.offset(i as isize)).offset(j as isize) =
                                        *(*da.offset(i as isize)).offset(j as isize);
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
    free(x as *mut ::core::ffi::c_void);
    free(y as *mut ::core::ffi::c_void);
    'port_c_scope_28690: {
        i = 0 as ::core::ffi::c_int;
        while i < n3 {
            'port_c_scope_28702: {
                free(*da.offset(i as isize) as *mut ::core::ffi::c_void);
            }
            i += 1;
        }
    }
    free(da as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn output_structures() {
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut itmp: ::core::ffi::c_int = 0;
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut lena: ::core::ffi::c_double = 0.;
    let mut lenb: ::core::ffi::c_double = 0.;
    let mut lenc: ::core::ffi::c_double = 0.;
    let mut t1: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut beta: ::core::ffi::c_double = 0.;
    let mut gamma: ::core::ffi::c_double = 0.;
    let mut CellV: ::core::ffi::c_double = 0.;
    let mut Cell_Volume: ::core::ffi::c_double = 0.;
    let mut fname1: [::core::ffi::c_char; 500] = [0; 500];
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    sprintf(
        &raw mut fname1 as *mut ::core::ffi::c_char,
        b"%s%s.cif\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
    );
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    Cell_Volume = fabs(CellV);
    lena = sqrt(fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    )));
    lenb = sqrt(fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    )));
    lenc = sqrt(fabs(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    )));
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    t1 = Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    if fabs(t1) < 1.0e-14f64 {
        alpha = 90.0f64;
    } else {
        alpha = acos(t1 / (lenb * lenc)) / PI * 180.0f64;
    }
    t1 = Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    if fabs(t1) < 1.0e-14f64 {
        beta = 90.0f64;
    } else {
        beta = acos(t1 / (lenc * lena)) / PI * 180.0f64;
    }
    t1 = Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    );
    if fabs(t1) < 1.0e-14f64 {
        gamma = 90.0f64;
    } else {
        gamma = acos(t1 / (lena * lenb)) / PI * 180.0f64;
    }
    fp = fopen(
        &raw mut fname1 as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp.is_null() {
        'port_c_scope_14383: {
            fprintf(
                fp,
                b"data_%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_audit_creation_date              2007-10-11\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_audit_creation_method            'Materials Studio'\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_symmetry_space_group_name_H-M    'P1'\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_symmetry_Int_Tables_number       1\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_symmetry_cell_setting            triclinic\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            fprintf(fp, b"loop_\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp,
                b"_symmetry_equiv_pos_as_xyz\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"  x,y,z\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_cell_length_a%26.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
                lena * BohrR,
            );
            fprintf(
                fp,
                b"_cell_length_b%26.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
                lenb * BohrR,
            );
            fprintf(
                fp,
                b"_cell_length_c%26.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
                lenc * BohrR,
            );
            fprintf(
                fp,
                b"_cell_angle_alpha%24.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
                alpha,
            );
            fprintf(
                fp,
                b"_cell_angle_beta %24.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
                beta,
            );
            fprintf(
                fp,
                b"_cell_angle_gamma%24.4f\n\0" as *const u8 as *const ::core::ffi::c_char,
                gamma,
            );
            fprintf(fp, b"loop_\n\0" as *const u8 as *const ::core::ffi::c_char);
            fprintf(
                fp,
                b"_atom_site_label\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_atom_site_type_symbol\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_atom_site_fract_x\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_atom_site_fract_y\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_atom_site_fract_z\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_atom_site_Uiso_or_equiv\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_atom_site_adp_type\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            fprintf(
                fp,
                b"_atom_site_occupancy\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_14408: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_14418: {
                        Cxyz[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                            .offset(Gc_AN as isize))
                        .offset(1 as ::core::ffi::c_int as isize);
                        Cxyz[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                            .offset(Gc_AN as isize))
                        .offset(2 as ::core::ffi::c_int as isize);
                        Cxyz[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz
                            .offset(Gc_AN as isize))
                        .offset(3 as ::core::ffi::c_int as isize);
                        *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                            .offset(1 as ::core::ffi::c_int as isize) = Dot_Product(
                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                            &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        ) * 0.5f64
                            / PI;
                        *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                            .offset(2 as ::core::ffi::c_int as isize) = Dot_Product(
                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                            &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        ) * 0.5f64
                            / PI;
                        *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                            .offset(3 as ::core::ffi::c_int as isize) = Dot_Product(
                            &raw mut Cxyz as *mut ::core::ffi::c_double,
                            &raw mut *(&raw mut CGlobals::rtv as *mut [::core::ffi::c_double; 4])
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        ) * 0.5f64
                            / PI;
                        'port_c_scope_14425: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= 3 as ::core::ffi::c_int {
                                'port_c_scope_14492: {
                                    itmp = *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                        .offset(i as isize)
                                        as ::core::ffi::c_int;
                                    if 1.0f64
                                        < *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                            .offset(i as isize)
                                    {
                                        'port_c_scope_14496: {
                                            *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                .offset(i as isize) = fabs(
                                                *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                    .offset(i as isize)
                                                    - itmp as ::core::ffi::c_double,
                                            );
                                        }
                                    } else if *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                        .offset(i as isize)
                                        < -1.0e-13f64
                                    {
                                        'port_c_scope_14499: {
                                            *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                .offset(i as isize) = fabs(
                                                *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                    .offset(i as isize)
                                                    + (abs(itmp) + 1 as ::core::ffi::c_int)
                                                        as ::core::ffi::c_double,
                                            );
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        k = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        j = *CGlobals::Spe_WhatAtom.offset(k as isize);
                        fprintf(
                            fp,
                            b"A%-6d%-3s%10.5f%10.5f%10.5f%10.5f  Uiso   1.00\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            Gc_AN,
                            &raw mut *(&raw mut CGlobals::Atom_Symbol
                                as *mut [::core::ffi::c_char; 4])
                                .offset(j as isize)
                                as *mut ::core::ffi::c_char,
                            *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                .offset(3 as ::core::ffi::c_int as isize),
                            0.0f64,
                        );
                    }
                    Gc_AN += 1;
                }
            }
            fclose(fp);
        }
    }
    sprintf(
        &raw mut fname1 as *mut ::core::ffi::c_char,
        b"%s%s.xyz\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut fname1 as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp.is_null() {
        'port_c_scope_14247: {
            fprintf(
                fp,
                b"%d\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::atomnum,
            );
            'port_c_scope_14249: {
                Gc_AN = 1 as ::core::ffi::c_int;
                while Gc_AN <= CGlobals::atomnum {
                    'port_c_scope_14260: {
                        k = *CGlobals::WhatSpecies.offset(Gc_AN as isize);
                        j = *CGlobals::Spe_WhatAtom.offset(k as isize);
                        fprintf(
                            fp,
                            b"%4s  %18.14f %18.14f %18.14f\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            &raw mut *(&raw mut CGlobals::Atom_Symbol
                                as *mut [::core::ffi::c_char; 4])
                                .offset(j as isize)
                                as *mut ::core::ffi::c_char,
                            *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                * BohrR,
                            *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                * BohrR,
                            *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                * BohrR,
                        );
                    }
                    Gc_AN += 1;
                }
            }
            fclose(fp);
        }
    }
}
pub const NULL: *mut ::core::ffi::c_void = ::core::ptr::null_mut::<::core::ffi::c_void>();

// Additional Rust storage namespace; original C variable names/symbols unchanged.
pub mod CGlobals {
    use super::{
        dcomplex, ompi_communicator_t, EXX_t, MPI_Comm, Type_DS_VNA, Type_Orbs_Grid, FILE,
    };
    unsafe extern "C" {
        pub(super) static mut stdout: *mut FILE;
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
        pub(super) static mut PrePara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut TempPara: [[::core::ffi::c_double; 3]; 30];
    }
    unsafe extern "C" {
        pub(super) static mut MD_TimeStep: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Beta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut ChemP: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut T: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GT: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut UH_dc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0_dc: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Una: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uzo: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut UvdW: ::core::ffi::c_double;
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
        pub(super) static mut Uzs: ::core::ffi::c_double;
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
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ucoh: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uatom: ::core::ffi::c_double;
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
        pub(super) static mut system_charge: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Gdiis_Mixing: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSx: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSy: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Total_SpinSz: ::core::ffi::c_double;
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
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol3: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W: ::core::ffi::c_double;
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
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut PAO_Nkmax: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Opt_criterion: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_SD_step: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orbitalOpt_criterion: ::core::ffi::c_double;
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
        pub(super) static mut NH_Ham: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_czeta: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NH_R: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut TempQ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GivenTemp: ::core::ffi::c_double;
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
        pub(super) static mut atnum_AtGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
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
        pub(super) static mut Scf_RestartFromFile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_disp_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Use_of_Collinear_Restart: ::core::ffi::c_int;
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
        pub(super) static mut MO_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_LUMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ForceConsistency_flag: ::core::ffi::c_int;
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
        pub(super) static mut force_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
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
        pub(super) static mut cellopt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rediagonalize_flag_overlap_matrix_ELPA1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CntOrb_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CntOrb_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_dclno_threading: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut pop_anal_aow_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OneD_Grid: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut remake_headfile: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid3_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid1_FE: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid2_FE: ::core::ffi::c_int;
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
        pub(super) static mut Correct_Position_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_Init_Velocity: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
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
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut openmp_threads_eq_procs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Constraint_NCS_switch: ::core::ffi::c_int;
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
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovS_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut recalc_EM: ::core::ffi::c_int;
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
        pub(super) static mut EKC_expand_core_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_FNAN_SNAN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EKC_Exact_invS_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Exc0_correction_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut PeriodicGamma_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FSNAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_FNAN: ::core::ffi::c_int;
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
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2C_S: ::core::ffi::c_int;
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
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Cnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NOHS_L: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptStartDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut OptEveryDIIS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut M_GDIIS_HISTORY: ::core::ffi::c_int;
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
        pub(super) static mut Max_Grid_Index: [::core::ffi::c_int; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Min_Grid_Index: [::core::ffi::c_int; 4];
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
        pub(super) static mut empty_occupation_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_occupation_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_flag: ::core::ffi::c_int;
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
        pub(super) static mut Past_Norm: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut Past_Utot: [::core::ffi::c_double; 10];
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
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
        pub(super) static mut TNum_CWFs: ::core::ffi::c_int;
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
        pub(super) static mut CWF_WindowF_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Energy_Decomposition: ::core::ffi::c_int;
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
        pub(super) static mut COHP_CellB3: *mut ::core::ffi::c_int;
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
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Band_kPathUnit: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Band_Nkpath: ::core::ffi::c_int;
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
        pub(super) static mut EGAC_Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Rp_f: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_zp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method_f: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_method: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Num: ::core::ffi::c_int;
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
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut L2L_ONAN: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GA_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Rcv_OLP_EGAC_Size: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Snd_DM_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_DM_EGAC: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Max_dim_GD_EGAC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_IA_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dim_GD_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_ONAN: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_dim_GA_EGAC: ::core::ffi::c_int;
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
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut U: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F6: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F4: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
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
        pub(super) static mut Num_Comm_World2_DCLNO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut myworld2_DCLNO: ::core::ffi::c_int;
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
        pub(super) static mut NAO_vec_tmp: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_OLPn_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBO_Fock_tmp: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut F_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut S_M2G_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS_NAO: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumF_NAO: ::core::ffi::c_int;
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
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut My_NGrid2_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NGrid1_Poisson: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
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
        pub(super) static mut bhandle2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_cols_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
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
    #[no_mangle]
    pub static mut CWF_Coef_NC: *mut *mut *mut *mut *mut *mut dcomplex =
        ::core::ptr::null::<*mut *mut *mut *mut *mut dcomplex>()
            as *mut *mut *mut *mut *mut *mut dcomplex;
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
