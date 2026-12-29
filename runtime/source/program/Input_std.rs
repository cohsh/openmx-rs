// Original source: source/Input_std.c.

#![allow(clippy::missing_safety_doc)]
extern "C" {
    fn acos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn asin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn cos(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sin(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn exp(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn log(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn sqrt(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn fabs(__x: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn atoi(__nptr: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    #[link_name = "port_malloc"]
    fn malloc(__size: size_t) -> *mut ::core::ffi::c_void;
    #[link_name = "port_free"]
    fn free(__ptr: *mut ::core::ffi::c_void);
    fn exit(__status: ::core::ffi::c_int) -> !;
    fn abs(__x: ::core::ffi::c_int) -> ::core::ffi::c_int;

    fn remove(__filename: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn rename(
        __old: *const ::core::ffi::c_char,
        __new: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    #[link_name = "port_fclose"]
    fn fclose(__stream: *mut FILE) -> ::core::ffi::c_int;
    fn fflush(__stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fopen"]
    fn fopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
    ) -> *mut FILE;
    fn freopen(
        __filename: *const ::core::ffi::c_char,
        __modes: *const ::core::ffi::c_char,
        __stream: *mut FILE,
    ) -> *mut FILE;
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
    fn sscanf(
        __s: *const ::core::ffi::c_char,
        __format: *const ::core::ffi::c_char,
        ...
    ) -> ::core::ffi::c_int;
    fn fgets(
        __s: *mut ::core::ffi::c_char,
        __n: ::core::ffi::c_int,
        __stream: *mut FILE,
    ) -> *mut ::core::ffi::c_char;
    fn ungetc(__c: ::core::ffi::c_int, __stream: *mut FILE) -> ::core::ffi::c_int;
    #[link_name = "port_fread"]
    fn fread(
        __ptr: *mut ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __stream: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    #[link_name = "port_fwrite"]
    fn fwrite(
        __ptr: *const ::core::ffi::c_void,
        __size: size_t,
        __n: size_t,
        __s: *mut FILE,
    ) -> ::core::ffi::c_ulong;
    fn strcpy(
        __dest: *mut ::core::ffi::c_char,
        __src: *const ::core::ffi::c_char,
    ) -> *mut ::core::ffi::c_char;
    fn strcmp(
        __s1: *const ::core::ffi::c_char,
        __s2: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn xyz2spherical(
        x: ::core::ffi::c_double,
        y: ::core::ffi::c_double,
        z: ::core::ffi::c_double,
        xo: ::core::ffi::c_double,
        yo: ::core::ffi::c_double,
        zo: ::core::ffi::c_double,
        S_coordinate: *mut ::core::ffi::c_double,
    );
    fn SEQ(str1: *mut ::core::ffi::c_char, str2: *mut ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn fnjoint2(
        name1: *mut ::core::ffi::c_char,
        name2: *mut ::core::ffi::c_char,
        name3: *mut ::core::ffi::c_char,
        name4: *mut ::core::ffi::c_char,
    );
    fn Allocate_Arrays(wherefrom: ::core::ffi::c_int);
    fn Determine_Cell_from_ECutoff(
        tv: *mut [::core::ffi::c_double; 4],
        ECut: ::core::ffi::c_double,
    );
    fn Generating_MP_Special_Kpt(
        atomnum: ::core::ffi::c_int,
        SpeciesNum: ::core::ffi::c_int,
        tv: *mut [::core::ffi::c_double; 4],
        Gxyz: *mut *mut ::core::ffi::c_double,
        InitN_USpin: *mut ::core::ffi::c_double,
        InitN_DSpin: *mut ::core::ffi::c_double,
        criterion_geo: ::core::ffi::c_double,
        SpinP_switch: ::core::ffi::c_int,
        WhatSpecies: *mut ::core::ffi::c_int,
        knum_i: ::core::ffi::c_int,
        knum_j: ::core::ffi::c_int,
        knum_k: ::core::ffi::c_int,
    );
    fn Cross_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
        c: *mut ::core::ffi::c_double,
    );
    fn Dot_Product(
        a: *mut ::core::ffi::c_double,
        b: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_double;
    fn rnd(width: ::core::ffi::c_double) -> ::core::ffi::c_double;
    fn toupper(__c: ::core::ffi::c_int) -> ::core::ffi::c_int;
    #[link_name = "port_MPI_Barrier"]
    fn MPI_Barrier(comm: MPI_Comm) -> ::core::ffi::c_int;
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
    fn input_string(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_char,
        defval: *const ::core::ffi::c_char,
    ) -> ::core::ffi::c_int;
    fn input_doublev(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_double,
        defval: *mut ::core::ffi::c_double,
    ) -> ::core::ffi::c_int;
    fn input_intv(
        key: *const ::core::ffi::c_char,
        nret: ::core::ffi::c_int,
        ret: *mut ::core::ffi::c_int,
        defval: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_find(key: *const ::core::ffi::c_char) -> *mut FILE;
    fn input_last(key: *const ::core::ffi::c_char) -> ::core::ffi::c_int;
    fn input_string2int(
        key: *const ::core::ffi::c_char,
        ret: *mut ::core::ffi::c_int,
        nvals: ::core::ffi::c_int,
        strval: *mut *mut ::core::ffi::c_char,
        ivals: *mut ::core::ffi::c_int,
    ) -> ::core::ffi::c_int;
    fn input_errorCount() -> ::core::ffi::c_int;
    fn TRAN_Input_std(
        comm1: MPI_Comm,
        Solver: ::core::ffi::c_int,
        SpinP_switch: ::core::ffi::c_int,
        filepath: *mut ::core::ffi::c_char,
        kBvalue: ::core::ffi::c_double,
        TRAN_eV2Hartree: ::core::ffi::c_double,
        Electronic_Temperature: ::core::ffi::c_double,
        output_hks: *mut ::core::ffi::c_int,
    );
    fn TRAN_Input_std_Atoms(comm1: MPI_Comm, Solver: ::core::ffi::c_int);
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
pub const PI: ::core::ffi::c_double = 3.1415926535897932384626f64;
pub const kB: ::core::ffi::c_double = 0.00008617251324000000f64;
pub const BohrR: ::core::ffi::c_double = 0.529177249f64;
pub const eV2Hartree: ::core::ffi::c_double = 27.2113845f64;
pub const electron_mass: ::core::ffi::c_double = 0.000910938291f64;
pub const unified_atomic_mass_unit: ::core::ffi::c_double = 1.660538921f64;
pub const YOUSO10: ::core::ffi::c_int = 500 as ::core::ffi::c_int;
pub const GL_Mesh: ::core::ffi::c_int = 300 as ::core::ffi::c_int;
pub const Host_ID: ::core::ffi::c_int = 0 as ::core::ffi::c_int;

pub const MAXBUF: ::core::ffi::c_int = 4096 as ::core::ffi::c_int;
pub const Max_Num_WF_Projs: ::core::ffi::c_int = 15 as ::core::ffi::c_int;
#[no_mangle]
pub unsafe extern "C" fn Input_std(mut file: *mut ::core::ffi::c_char) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp_check: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp1: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut itmp: ::core::ffi::c_int = 0;
    let mut num_wannier_total_projectors: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut mul: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0 as ::core::ffi::c_int;
    let mut r_vec: [::core::ffi::c_double; 40] = [0.; 40];
    let mut r_vec2: [::core::ffi::c_double; 20] = [0.; 20];
    let mut i_vec: [::core::ffi::c_int; 60] = [0; 60];
    let mut i_vec2: [::core::ffi::c_int; 60] = [0; 60];
    let mut s_vec: [*mut ::core::ffi::c_char; 60] =
        [::core::ptr::null_mut::<::core::ffi::c_char>(); 60];
    let mut Species: [::core::ffi::c_char; 500] = [0; 500];
    let mut OrbPol: [::core::ffi::c_char; 500] = [0; 500];
    let mut ecutoff1dfft: ::core::ffi::c_double = 0.;
    let mut mx: ::core::ffi::c_double = 0.;
    let mut my: ::core::ffi::c_double = 0.;
    let mut mz: ::core::ffi::c_double = 0.;
    let mut tmp: ::core::ffi::c_double = 0.;
    let mut tmpx: ::core::ffi::c_double = 0.;
    let mut tmpy: ::core::ffi::c_double = 0.;
    let mut tmpz: ::core::ffi::c_double = 0.;
    let mut S_coordinate: [::core::ffi::c_double; 3] = [0.; 3];
    let mut length: ::core::ffi::c_double = 0.;
    let mut x: ::core::ffi::c_double = 0.;
    let mut y: ::core::ffi::c_double = 0.;
    let mut z: ::core::ffi::c_double = 0.;
    let mut orbitalopt: ::core::ffi::c_int = 0;
    let mut buf: [::core::ffi::c_char; 4096] = [0; 4096];
    let mut file_check: [::core::ffi::c_char; 500] = [0; 500];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut myid_original: ::core::ffi::c_int = 0;
    let mut output_hks: ::core::ffi::c_int = 0;
    let mut ret: ::core::ffi::c_int = 0;
    let mut numprocs1: ::core::ffi::c_int = 0;
    let mut a: ::core::ffi::c_int = 0;
    let mut b: ::core::ffi::c_int = 0;
    let mut c: ::core::ffi::c_int = 0;
    let mut d: ::core::ffi::c_int = 0;
    let mut dum_Nmul: ::core::ffi::c_int = 0;
    let mut dum_l: ::core::ffi::c_int = 0;
    let mut dum_mul: ::core::ffi::c_int = 0;
    let mut Uval: ::core::ffi::c_double = 0.;
    let mut Jval: ::core::ffi::c_double = 0.;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    MPI_Comm_rank(CGlobals::MPI_COMM_WORLD1, &raw mut myid_original);
    if input_open(file) == 0 as ::core::ffi::c_int {
        'port_c_scope_51705: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_string(
        b"System.CurrentDirectory\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        b"./\0" as *const u8 as *const ::core::ffi::c_char,
    );
    if strcmp(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        b"./\0" as *const u8 as *const ::core::ffi::c_char,
    ) == 0 as ::core::ffi::c_int
    {
        'port_c_scope_51675: {
            input_string(
                b"System.CurrrentDirectory\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                b"./\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    let mut tmp_filepath: [::core::ffi::c_char; 500] = [0; 500];
    strcpy(
        &raw mut tmp_filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
    );
    sprintf(
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        b"%s/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut tmp_filepath as *mut ::core::ffi::c_char,
    );
    input_string(
        b"System.Name\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_string(
        b"DATA.PATH\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFT_DATA_PATH as *mut ::core::ffi::c_char,
        b"../DFT_DATA19\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_int(
        b"level.of.stdout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::level_stdout,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"level.of.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::level_fileout,
        1 as ::core::ffi::c_int,
    );
    input_logical(
        b"memory.usage.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::memoryusage_fileout,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"monitoring.memory.usage\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::monitoring_memory_usage,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::MPI_spawn_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_51574: {
            let mut fname: [::core::ffi::c_char; 500] = [0; 500];
            sprintf(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"%s%s.std\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
            );
            CGlobals::MPI_spawn_stream = freopen(
                &raw mut fname as *mut ::core::ffi::c_char,
                b"w\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::stdout,
            );
        }
    }
    if CGlobals::level_stdout < -(1 as ::core::ffi::c_int)
        || (3 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_51554: {
            printf(
                b"Invalid value of level.of.stdout\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            po += 1;
        }
    }
    if CGlobals::level_fileout < 0 as ::core::ffi::c_int
        || (3 as ::core::ffi::c_int) < CGlobals::level_fileout
    {
        'port_c_scope_51535: {
            printf(
                b"Invalid value of level.of.fileout\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            po += 1;
        }
    }
    input_logical(
        b"scf.ProExpn.VNA\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ProExpn_VNA,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"scf.BufferL.VNA\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::BufferL_ProVNA,
        6 as ::core::ffi::c_int,
    );
    input_int(
        b"scf.RadialF.VNA\0" as *const u8 as *const ::core::ffi::c_char,
        (&raw mut CGlobals::List_YOUSO as *mut ::core::ffi::c_int)
            .offset(34 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_int,
        12 as ::core::ffi::c_int,
    );
    input_double(
        b"scf.energycutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Grid_Ecut,
        220.0f64,
    );
    input_logical(
        b"scf.MPI.tuned.grids\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MPI_tunedgrid_flag,
        0 as ::core::ffi::c_int,
    );
    i_vec2[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec2[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec2[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    input_intv(
        b"scf.Ngrid\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::Ngrid1 = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::Ngrid2 = i_vec[1 as ::core::ffi::c_int as usize];
    CGlobals::Ngrid3 = i_vec[2 as ::core::ffi::c_int as usize];
    if CGlobals::Ngrid1 == 0 as ::core::ffi::c_int
        && CGlobals::Ngrid2 == 0 as ::core::ffi::c_int
        && CGlobals::Ngrid3 == 0 as ::core::ffi::c_int
    {
        CGlobals::Ngrid_fixed_flag = 0 as ::core::ffi::c_int;
    } else {
        CGlobals::Ngrid_fixed_flag = 1 as ::core::ffi::c_int;
    }
    if CGlobals::Ngrid_fixed_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_51231: {
            i = divisible_cheker(CGlobals::Ngrid1);
            j = divisible_cheker(CGlobals::Ngrid2);
            k = divisible_cheker(CGlobals::Ngrid3);
            if i * j * k == 0 as ::core::ffi::c_int {
                'port_c_scope_51237: {
                    printf(
                        b"scf.Ngrid must be divisible by \n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(b"    \0" as *const u8 as *const ::core::ffi::c_char);
                    'port_c_scope_51240: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::NfundamentalNum {
                            'port_c_scope_51259: {
                                printf(
                                    b"%3d \0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::fundamentalNum[i as usize],
                                );
                            }
                            i += 1;
                        }
                    }
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    input_int(
        b"Species.Number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SpeciesNum,
        0 as ::core::ffi::c_int,
    );
    CGlobals::real_SpeciesNum = CGlobals::SpeciesNum;
    if CGlobals::SpeciesNum <= 0 as ::core::ffi::c_int {
        'port_c_scope_51205: {
            printf(b"Species.Number may be wrong.\n\0" as *const u8 as *const ::core::ffi::c_char);
            po += 1;
        }
    }
    CGlobals::List_YOUSO[18 as ::core::ffi::c_int as usize] = CGlobals::SpeciesNum;
    Allocate_Arrays(0 as ::core::ffi::c_int);
    input_logical(
        b"scf.Hubbard.U\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Hub_U_switch,
        0 as ::core::ffi::c_int,
    );
    CGlobals::Hub_Type = 0 as ::core::ffi::c_int;
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_51169: {
            input_int(
                b"scf.DFTU.Type\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Hub_Type,
                1 as ::core::ffi::c_int,
            );
        }
    }
    if CGlobals::Hub_Type == 2 as ::core::ffi::c_int {
        'port_c_scope_51155: {
            input_logical(
                b"scf.Yukawa\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Yukawa_on,
                0 as ::core::ffi::c_int,
            );
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
    {
        'port_c_scope_51068: {
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"sFLL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"sAMF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            s_vec[2 as ::core::ffi::c_int as usize] =
                b"cFLL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            s_vec[3 as ::core::ffi::c_int as usize] =
                b"cAMF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[3 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
            input_string2int(
                b"scf.dc.Type\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::dc_Type,
                4 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
    {
        'port_c_scope_51048: {
            input_double(
                b"scf.Slater.Ratio\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::slater_ratio,
                0.625f64,
            );
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"DUAL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"ONSITE\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"FULL\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"scf.Hubbard.Occupation\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Hub_U_occupation,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"OFF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"Atoms\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"Species\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"Atoms2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"Species2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    input_string2int(
        b"orbitalOpt.Method\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut orbitalopt,
        5 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    match orbitalopt {
        0 => 'port_c_scope_50903: {
            CGlobals::Cnt_switch = 0 as ::core::ffi::c_int;
        }
        1 => 'port_c_scope_50888: {
            CGlobals::Cnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::RCnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::SCnt_switch = 0 as ::core::ffi::c_int;
        }
        2 => 'port_c_scope_50869: {
            CGlobals::Cnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::RCnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::ACnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::SCnt_switch = 0 as ::core::ffi::c_int;
        }
        3 => 'port_c_scope_50854: {
            CGlobals::Cnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::RCnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::SCnt_switch = 1 as ::core::ffi::c_int;
        }
        4 => 'port_c_scope_50835: {
            CGlobals::Cnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::RCnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::ACnt_switch = 1 as ::core::ffi::c_int;
            CGlobals::SCnt_switch = 1 as ::core::ffi::c_int;
        }
        _ => {}
    }
    fp = input_find(b"<Definition.of.Atomic.Species\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_49703: {
            'port_c_scope_49704: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_49747: {
                        fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
                        sscanf(
                            &raw mut buf as *mut ::core::ffi::c_char,
                            b"%s %s %s %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            *CGlobals::SpeName.offset(i as isize),
                            *CGlobals::SpeBasis.offset(i as isize),
                            *CGlobals::SpeVPS.offset(i as isize),
                            CGlobals::Spe_AtomicMass.offset(i as isize)
                                as *mut ::core::ffi::c_double,
                        );
                        SpeciesString2int(i);
                    }
                    i += 1;
                }
            }
            ungetc('\n' as i32, fp);
            if input_last(
                b"Definition.of.Atomic.Species>\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                'port_c_scope_49708: {
                    po += 1;
                    if myid == Host_ID {
                        'port_c_scope_49721: {
                            printf(
                                b"Format error for Definition.of.Atomic.Species\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        'port_c_scope_49643: {
            'port_c_scope_49644: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_49648: {
                        printf(
                            b"<Input_std>  %i Name  %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *CGlobals::SpeName.offset(i as isize),
                        );
                        printf(
                            b"<Input_std>  %i Basis %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *CGlobals::SpeBasis.offset(i as isize),
                        );
                        printf(
                            b"<Input_std>  %i VPS   %s\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            i,
                            *CGlobals::SpeVPS.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    'port_c_scope_10760: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_49602: {
                if CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize]
                    < *CGlobals::Spe_MaxL_Basis.offset(i as isize)
                {
                    CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize] =
                        *CGlobals::Spe_MaxL_Basis.offset(i as isize);
                }
            }
            i += 1;
        }
    }
    CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize] =
        CGlobals::List_YOUSO[35 as ::core::ffi::c_int as usize] + CGlobals::BufferL_ProVNA;
    CGlobals::Number_of_Electrons_Species_flag = 0 as ::core::ffi::c_int;
    fp = input_find(b"<Number.of.Electrons.Species\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_49504: {
            CGlobals::Number_of_Electrons_Species_flag = 1 as ::core::ffi::c_int;
            'port_c_scope_49506: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_49527: {
                        fscanf(
                            fp,
                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut Species as *mut ::core::ffi::c_char,
                        );
                        j = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                        fscanf(
                            fp,
                            b"%lf\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::Number_of_Electrons_Species.offset(j as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(
                b"Number.of.Electrons.Species>\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                'port_c_scope_49509: {
                    printf(
                        b"Format error for Number.of.Electrons.Species\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    i = 0 as ::core::ffi::c_int;
    s_vec[i as usize] =
        b"NOMD\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 0 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NVE\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 1 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NVT_VS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 2 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"Opt\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 3 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"EF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 4 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"BFGS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 5 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 6 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"DIIS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 7 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"Constraint_DIIS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 8 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NVT_NH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 9 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"Opt_LBFGS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 10 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NVT_VS2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 11 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"EvsLC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 12 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NEB\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 13 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NVT_VS4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 14 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NVT_Langevin\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 15 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"DF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 16 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"OptC1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 17 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"OptC2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 18 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"OptC3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 19 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"OptC4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 20 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"OptC5\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 21 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RFC1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 22 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RFC2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 23 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RFC3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 24 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RFC4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 25 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RFC5\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 26 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NPT_VS_PR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 27 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NPT_VS_WV\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 28 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NPT_NH_PR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 29 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"NPT_NH_WV\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 30 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RFC6\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 31 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"RFC7\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 32 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"OptC6\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 33 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"OptC7\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 34 as ::core::ffi::c_int;
    i += 1;
    j = input_string2int(
        b"MD.Type\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_switch,
        i,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if j == -(1 as ::core::ffi::c_int) {
        'port_c_scope_48841: {
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::MD_switch == 13 as ::core::ffi::c_int {
        'port_c_scope_48832: {
            CGlobals::neb_type_switch = 1 as ::core::ffi::c_int;
        }
    }
    CGlobals::cellopt_switch = 0 as ::core::ffi::c_int;
    if CGlobals::MD_switch == 17 as ::core::ffi::c_int {
        'port_c_scope_48732: {
            CGlobals::MD_switch = 17 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 18 as ::core::ffi::c_int {
        'port_c_scope_48735: {
            CGlobals::MD_switch = 17 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 2 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 19 as ::core::ffi::c_int {
        'port_c_scope_48738: {
            CGlobals::MD_switch = 17 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 3 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 20 as ::core::ffi::c_int {
        'port_c_scope_48741: {
            CGlobals::MD_switch = 17 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 4 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 21 as ::core::ffi::c_int {
        'port_c_scope_48744: {
            CGlobals::MD_switch = 17 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 5 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 33 as ::core::ffi::c_int {
        'port_c_scope_48747: {
            CGlobals::MD_switch = 17 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 6 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 34 as ::core::ffi::c_int {
        'port_c_scope_48750: {
            CGlobals::MD_switch = 17 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 7 as ::core::ffi::c_int;
        }
    }
    if CGlobals::MD_switch == 22 as ::core::ffi::c_int {
        'port_c_scope_48551: {
            CGlobals::MD_switch = 18 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 1 as ::core::ffi::c_int;
            if myid == Host_ID {
                'port_c_scope_48712: {
                    printf(
                        b"The optimizer is not supported.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else if CGlobals::MD_switch == 23 as ::core::ffi::c_int {
        'port_c_scope_48554: {
            CGlobals::MD_switch = 18 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 2 as ::core::ffi::c_int;
            if myid == Host_ID {
                'port_c_scope_48680: {
                    printf(
                        b"The optimizer is not supported.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else if CGlobals::MD_switch == 24 as ::core::ffi::c_int {
        'port_c_scope_48557: {
            CGlobals::MD_switch = 18 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 3 as ::core::ffi::c_int;
            if myid == Host_ID {
                'port_c_scope_48648: {
                    printf(
                        b"The optimizer is not supported.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else if CGlobals::MD_switch == 25 as ::core::ffi::c_int {
        'port_c_scope_48560: {
            CGlobals::MD_switch = 18 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 4 as ::core::ffi::c_int;
            if myid == Host_ID {
                'port_c_scope_48616: {
                    printf(
                        b"The optimizer is not supported.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else if CGlobals::MD_switch == 26 as ::core::ffi::c_int {
        'port_c_scope_48563: {
            CGlobals::MD_switch = 18 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 5 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 31 as ::core::ffi::c_int {
        'port_c_scope_48566: {
            CGlobals::MD_switch = 18 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 6 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 32 as ::core::ffi::c_int {
        'port_c_scope_48569: {
            CGlobals::MD_switch = 18 as ::core::ffi::c_int;
            CGlobals::cellopt_switch = 7 as ::core::ffi::c_int;
        }
    }
    input_int(
        b"MD.maxIter\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_IterNumber,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::MD_IterNumber < 1 as ::core::ffi::c_int {
        'port_c_scope_48527: {
            printf(
                b"MD_IterNumber=%i should be over 0.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::MD_IterNumber,
            );
            po += 1;
        }
    }
    if CGlobals::MD_switch == 16 as ::core::ffi::c_int
        && CGlobals::MD_IterNumber != 7 as ::core::ffi::c_int
    {
        'port_c_scope_48506: {
            printf(
                b"MD_IterNumber=%i should be 7 for the delta-factor calculation.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::MD_IterNumber,
            );
            po += 1;
        }
    }
    input_int(
        b"MD.Current.Iter\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_Current_Iter,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"MD.TimeStep\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_TimeStep,
        0.5f64,
    );
    if CGlobals::MD_TimeStep < 0.0f64 {
        'port_c_scope_48473: {
            printf(
                b"MD.TimeStep=%lf should be over 0.\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::MD_TimeStep,
            );
            po += 1;
        }
    }
    input_double(
        b"MD.Opt.criterion\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_Opt_criterion,
        0.0003f64,
    );
    input_int(
        b"MD.Opt.DIIS.History\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::M_GDIIS_HISTORY,
        2 as ::core::ffi::c_int,
    );
    input_int(
        b"MD.Opt.StartDIIS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::OptStartDIIS,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"MD.Opt.EveryDIIS\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::OptEveryDIIS,
        200000 as ::core::ffi::c_int,
    );
    input_double(
        b"MD.EvsLC.Step\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_EvsLattice_Step,
        0.4f64,
    );
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_intv(
        b"MD.EvsLC.flag\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::MD_EvsLattice_flag as *mut ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_logical(
        b"MD.Out.ABC\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_OutABC,
        0 as ::core::ffi::c_int,
    );
    i = 0 as ::core::ffi::c_int;
    s_vec[i as usize] =
        b"Schlegel\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 1 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"iden\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 0 as ::core::ffi::c_int;
    i += 1;
    s_vec[i as usize] =
        b"FF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = 2 as ::core::ffi::c_int;
    i += 1;
    j = input_string2int(
        b"MD.Opt.Init.Hessian\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Initial_Hessian_flag,
        i,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if (19 as ::core::ffi::c_int) < CGlobals::M_GDIIS_HISTORY {
        'port_c_scope_48302: {
            printf(
                b"MD.Opt.DIIS.History should be lower than 19.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::MD_switch == 2 as ::core::ffi::c_int
        || CGlobals::MD_switch == 9 as ::core::ffi::c_int
        || CGlobals::MD_switch == 11 as ::core::ffi::c_int
        || CGlobals::MD_switch == 14 as ::core::ffi::c_int
        || CGlobals::MD_switch == 15 as ::core::ffi::c_int
        || CGlobals::MD_switch == 27 as ::core::ffi::c_int
        || CGlobals::MD_switch == 28 as ::core::ffi::c_int
        || CGlobals::MD_switch == 29 as ::core::ffi::c_int
        || CGlobals::MD_switch == 30 as ::core::ffi::c_int
    {
        'port_c_scope_47988: {
            fp = input_find(b"<MD.TempControl\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_47991: {
                    fscanf(
                        fp,
                        b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::TempNum,
                    );
                    if CGlobals::MD_switch == 2 as ::core::ffi::c_int
                        || CGlobals::MD_switch == 11 as ::core::ffi::c_int
                        || CGlobals::MD_switch == 14 as ::core::ffi::c_int
                        || CGlobals::MD_switch == 27 as ::core::ffi::c_int
                        || CGlobals::MD_switch == 28 as ::core::ffi::c_int
                    {
                        'port_c_scope_48012: {
                            CGlobals::NumScale[0 as ::core::ffi::c_int as usize] =
                                0 as ::core::ffi::c_int;
                            'port_c_scope_48102: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= CGlobals::TempNum {
                                    'port_c_scope_48134: {
                                        fscanf(
                                            fp,
                                            b"%d %d %lf %lf\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            (&raw mut CGlobals::NumScale as *mut ::core::ffi::c_int)
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_int,
                                            (&raw mut CGlobals::IntScale as *mut ::core::ffi::c_int)
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_int,
                                            (&raw mut CGlobals::TempScale
                                                as *mut ::core::ffi::c_double)
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            (&raw mut CGlobals::RatScale
                                                as *mut ::core::ffi::c_double)
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                        );
                                        CGlobals::TempPara[i as usize]
                                            [1 as ::core::ffi::c_int as usize] =
                                            CGlobals::NumScale[i as usize] as ::core::ffi::c_double;
                                        CGlobals::TempPara[i as usize]
                                            [2 as ::core::ffi::c_int as usize] =
                                            CGlobals::TempScale[i as usize];
                                    }
                                    i += 1;
                                }
                            }
                            CGlobals::TempPara[0 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize] =
                                0 as ::core::ffi::c_int as ::core::ffi::c_double;
                            CGlobals::TempPara[0 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize] = CGlobals::TempPara
                                [1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize];
                        }
                    } else if CGlobals::MD_switch == 9 as ::core::ffi::c_int
                        || CGlobals::MD_switch == 15 as ::core::ffi::c_int
                        || CGlobals::MD_switch == 29 as ::core::ffi::c_int
                        || CGlobals::MD_switch == 30 as ::core::ffi::c_int
                    {
                        'port_c_scope_48015: {
                            'port_c_scope_48016: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= CGlobals::TempNum {
                                    'port_c_scope_48048: {
                                        fscanf(
                                            fp,
                                            b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                            (&raw mut *(&raw mut CGlobals::TempPara
                                                as *mut [::core::ffi::c_double; 3])
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_double)
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            (&raw mut *(&raw mut CGlobals::TempPara
                                                as *mut [::core::ffi::c_double; 3])
                                                .offset(i as isize)
                                                as *mut ::core::ffi::c_double)
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            CGlobals::TempPara[0 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize] =
                                0 as ::core::ffi::c_int as ::core::ffi::c_double;
                            CGlobals::TempPara[0 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize] = CGlobals::TempPara
                                [1 as ::core::ffi::c_int as usize]
                                [2 as ::core::ffi::c_int as usize];
                        }
                    }
                    if input_last(b"MD.TempControl>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_47996: {
                            printf(
                                b"Format error for MD.TempControl\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    fp = input_find(b"<MD.CellPressureControl\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_47857: {
            fscanf(
                fp,
                b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::PreNum,
            );
            'port_c_scope_47859: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::PreNum {
                    'port_c_scope_47908: {
                        fscanf(
                            fp,
                            b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (&raw mut *(&raw mut CGlobals::PrePara
                                as *mut [::core::ffi::c_double; 3])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut CGlobals::PrePara
                                as *mut [::core::ffi::c_double; 3])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                        CGlobals::PrePara[i as usize][2 as ::core::ffi::c_int as usize] =
                            CGlobals::PrePara[i as usize][2 as ::core::ffi::c_int as usize]
                                * 0.3398827f64
                                * 0.0001f64;
                    }
                    i += 1;
                }
            }
            CGlobals::PrePara[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                0 as ::core::ffi::c_int as ::core::ffi::c_double;
            CGlobals::PrePara[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                CGlobals::PrePara[1 as ::core::ffi::c_int as usize]
                    [2 as ::core::ffi::c_int as usize];
            if input_last(b"MD.CellPressureControl>\0" as *const u8 as *const ::core::ffi::c_char)
                == 0
            {
                'port_c_scope_47864: {
                    printf(
                        b"Format error for MD.CellPressureControl\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    input_double(
        b"NH.Mass.HeatBath\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TempQ,
        20.0f64,
    );
    input_double(
        b"NPT.Mass.Barostat\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::PresW,
        0.0f64,
    );
    CGlobals::PresW = CGlobals::PresW * (unified_atomic_mass_unit / electron_mass);
    input_double(
        b"MD.TempTolerance\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::TempTol,
        100.0f64,
    );
    i = 0 as ::core::ffi::c_int;
    s_vec[i as usize] =
        b"none\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = i;
    i += 1;
    s_vec[i as usize] =
        b"cubic\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = i;
    i += 1;
    s_vec[i as usize] =
        b"ortho\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[i as usize] = i;
    i += 1;
    input_string2int(
        b"NPT.LatticeRestriction\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LatticeRestriction,
        i,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_double(
        b"Langevin.Friction.Factor\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::FricFac,
        0.001f64,
    );
    fp = input_find(b"<NPT.WV.F0\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_47659: {
            'port_c_scope_47660: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_47681: {
                        fscanf(
                            fp,
                            b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (&raw mut *(&raw mut CGlobals::NPT_WV_F0
                                as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut CGlobals::NPT_WV_F0
                                as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut CGlobals::NPT_WV_F0
                                as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(b"NPT.WV.F0>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_47663: {
                    printf(
                        b"Format error for NPT_WV_F0\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    input_logical(
        b"LNO.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LNO_flag,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"CWF.Calc\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CWF_Calc,
        0 as ::core::ffi::c_int,
    );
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
        b"Cluster-DIIS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[7 as ::core::ffi::c_int as usize] =
        b"Krylov\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[8 as ::core::ffi::c_int as usize] =
        b"Cluster2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[9 as ::core::ffi::c_int as usize] =
        b"EGAC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[10 as ::core::ffi::c_int as usize] =
        b"DC-LNO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[11 as ::core::ffi::c_int as usize] =
        b"Cluster-LNO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    i_vec[5 as ::core::ffi::c_int as usize] = 6 as ::core::ffi::c_int;
    i_vec[6 as ::core::ffi::c_int as usize] = 7 as ::core::ffi::c_int;
    i_vec[7 as ::core::ffi::c_int as usize] = 8 as ::core::ffi::c_int;
    i_vec[8 as ::core::ffi::c_int as usize] = 9 as ::core::ffi::c_int;
    i_vec[9 as ::core::ffi::c_int as usize] = 10 as ::core::ffi::c_int;
    i_vec[10 as ::core::ffi::c_int as usize] = 11 as ::core::ffi::c_int;
    i_vec[11 as ::core::ffi::c_int as usize] = 12 as ::core::ffi::c_int;
    input_string2int(
        b"scf.EigenvalueSolver\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Solver,
        12 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::Solver == 11 as ::core::ffi::c_int || CGlobals::Solver == 12 as ::core::ffi::c_int
    {
        'port_c_scope_47449: {
            CGlobals::LNO_flag = 1 as ::core::ffi::c_int;
        }
    }
    if CGlobals::Solver == 1 as ::core::ffi::c_int {
        'port_c_scope_47423: {
            if myid == Host_ID {
                'port_c_scope_47435: {
                    printf(
                        b"The recursion method is not supported anymore.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Solver == 6 as ::core::ffi::c_int {
        'port_c_scope_47397: {
            if myid == Host_ID {
                'port_c_scope_47409: {
                    printf(
                        b"The GDC method is not supported anymore.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"dstevx\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"dstegr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"dstedc\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"dsteqr\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"scf.lapack.dste\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::dste_flag,
        4 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"elpa2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"lapack\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"elpa1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"scf.eigen.lib\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::scf_eigen_lib_flag,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::Solver == 1 as ::core::ffi::c_int {
        'port_c_scope_47243: {
            if myid == Host_ID {
                'port_c_scope_47255: {
                    printf(
                        b"Recursion method is not supported in this version.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_logical(
        b"scf.dclno.threading\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::scf_dclno_threading,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"scf.MP.criterion\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Criterion_MP_Special_Kpt,
        1.0e-5f64,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"GCenter\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"none\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"REGULAR\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"scf.Generation.Kpoint\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::way_of_kpoint,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::Solver == 4 as ::core::ffi::c_int
        && CGlobals::way_of_kpoint == 2 as ::core::ffi::c_int
    {
        'port_c_scope_47135: {
            if myid == Host_ID {
                'port_c_scope_47147: {
                    printf(
                        b"The Monkhorst-Pack is not supported for NEGF.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::way_of_kpoint != 3 as ::core::ffi::c_int
    {
        'port_c_scope_47098: {
            if myid == Host_ID {
                'port_c_scope_47110: {
                    printf(
                        b"For CWF calculation, only GCenter for scf.Generation.Kpoint is supported.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && !(CGlobals::Solver == 2 as ::core::ffi::c_int
            || CGlobals::Solver == 3 as ::core::ffi::c_int)
    {
        'port_c_scope_47054: {
            if myid == Host_ID {
                'port_c_scope_47066: {
                    printf(
                        b"Fo the CWF calculation, only Cluster and Band are supported for scf.EigenvalueSolver.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_logical(
        b"FT.files.save\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::FT_files_save,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"FT.files.read\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::FT_files_read,
        0 as ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"LDA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"LSDA-CA\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"LSDA-PW\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"GGA-PBE\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"HSE\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[5 as ::core::ffi::c_int as usize] =
        b"NLX\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    i_vec[5 as ::core::ffi::c_int as usize] = 6 as ::core::ffi::c_int;
    input_string2int(
        b"scf.XcType\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::XC_switch,
        6 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"On\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"NC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"scf.SpinPolarization\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SpinP_switch,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
        CGlobals::List_YOUSO[23 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    }
    if CGlobals::XC_switch == 3 as ::core::ffi::c_int && CGlobals::Solver == 8 as ::core::ffi::c_int
    {
        'port_c_scope_46822: {
            if myid == Host_ID {
                'port_c_scope_46834: {
                    printf(
                        b"Krylov subspace method is not supported for non-collinear calculations.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::XC_switch == 1 as ::core::ffi::c_int
        && 1 as ::core::ffi::c_int <= CGlobals::SpinP_switch
    {
        'port_c_scope_46791: {
            if myid == Host_ID {
                'port_c_scope_46803: {
                    printf(
                        b"SpinP_switch should be OFF for this exchange functional.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"on2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    input_string2int(
        b"scf.Constraint.NC.Spin\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Constraint_NCS_switch,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int
        && 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
    {
        'port_c_scope_46700: {
            if myid == Host_ID {
                'port_c_scope_46712: {
                    printf(
                        b"The constraint scheme is not supported for a collinear DFT calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
        && CGlobals::Hub_U_occupation != 2 as ::core::ffi::c_int
    {
        'port_c_scope_46662: {
            if myid == Host_ID {
                'port_c_scope_46674: {
                    printf(
                        b"The constraint scheme is supported in case of scf.Hubbard.Occupation=dual.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_double(
        b"scf.Constraint.NC.Spin.V\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Constraint_NCS_V,
        0.0f64,
    );
    CGlobals::Constraint_NCS_V = CGlobals::Constraint_NCS_V / eV2Hartree;
    input_logical(
        b"scf.SpinOrbit.Coupling\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SO_switch,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_46602: {
            if myid == Host_ID {
                'port_c_scope_46614: {
                    printf(
                        b"Spin-orbit coupling is not supported for collinear DFT calculations.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_46571: {
            if myid == Host_ID {
                'port_c_scope_46583: {
                    printf(
                        b"scf.SpinOrbit.Coupling must be OFF when scf.SpinPolarization=OFF\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::SO_factor_flag = 0 as ::core::ffi::c_int;
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_46422: {
            fp = input_find(b"<scf.SO.factor\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_46425: {
                    CGlobals::SO_factor_flag = 1 as ::core::ffi::c_int;
                    'port_c_scope_46427: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_46511: {
                                'port_c_scope_46512: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= 3 as ::core::ffi::c_int {
                                        'port_c_scope_46516: {
                                            *(*CGlobals::SO_factor.offset(i as isize))
                                                .offset(l as isize) = 1.0f64;
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    'port_c_scope_46428: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_46449: {
                                fscanf(
                                    fp,
                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                );
                                j = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                'port_c_scope_46452: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= 3 as ::core::ffi::c_int {
                                        'port_c_scope_46456: {
                                            fscanf(
                                                fp,
                                                b"%s %lf\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut buf as *mut ::core::ffi::c_char,
                                                (*CGlobals::SO_factor.offset(j as isize))
                                                    .offset(l as isize)
                                                    as *mut ::core::ffi::c_double,
                                            );
                                        }
                                        l += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"scf.SO.factor>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_46431: {
                            printf(
                                b"Format error for scf.SO.factor\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    input_logical(
        b"scf.partialCoreCorrection\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::PCC_switch,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::PCC_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_46381: {
            if myid == Host_ID {
                'port_c_scope_46393: {
                    printf(
                        b"scf.partialCoreCorrection should be always switched on.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    fp = input_find(b"<scf.pcc.opencore\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_46266: {
            'port_c_scope_46267: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_46288: {
                        fscanf(
                            fp,
                            b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut Species as *mut ::core::ffi::c_char,
                        );
                        j = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                        fscanf(
                            fp,
                            b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                            CGlobals::Spe_OpenCore_flag.offset(j as isize)
                                as *mut ::core::ffi::c_int,
                        );
                        if *CGlobals::Spe_OpenCore_flag.offset(j as isize)
                            == 0 as ::core::ffi::c_int
                            || *CGlobals::Spe_OpenCore_flag.offset(j as isize)
                                == 1 as ::core::ffi::c_int
                            || *CGlobals::Spe_OpenCore_flag.offset(j as isize)
                                == -(1 as ::core::ffi::c_int)
                        {
                            'port_c_scope_46294: {}
                        } else {
                            'port_c_scope_46295: {
                                printf(
                                    b"Valid input for scf.pcc.opencore is 0, -1, or 1.\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                po += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if input_last(b"scf.pcc.opencore>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_46270: {
                    printf(
                        b"Format error for scf.pcc.opencore\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    input_logical(
        b"scf.NC.Zeeman.Spin\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Zeeman_NCS_switch,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_46221: {
            if myid == Host_ID {
                'port_c_scope_46233: {
                    printf(
                        b"The Zeeman term is not supported for a collinear DFT calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_U_occupation != 2 as ::core::ffi::c_int
    {
        'port_c_scope_46184: {
            if myid == Host_ID {
                'port_c_scope_46196: {
                    printf(
                        b"The Zeeman term for spin is supported in case of scf.Hubbard.Occupation=dual.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if 1 as ::core::ffi::c_int <= CGlobals::Constraint_NCS_switch
        && CGlobals::Zeeman_NCS_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_46147: {
            if myid == Host_ID {
                'port_c_scope_46159: {
                    printf(
                        b"For spin magnetic moment, the constraint scheme and the Zeeman term\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"are mutually exclusive.  Check your input file.\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_double(
        b"scf.NC.Mag.Field.Spin\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Mag_Field_Spin,
        0.0f64,
    );
    CGlobals::Mag_Field_Spin = CGlobals::Mag_Field_Spin / (2.35051742f64 * 100000.0f64);
    input_logical(
        b"scf.NC.Zeeman.Orbital\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Zeeman_NCO_switch,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int
        && CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_46084: {
            if myid == Host_ID {
                'port_c_scope_46096: {
                    printf(
                        b"The Zeeman term is not supported for a collinear DFT calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_U_occupation != 2 as ::core::ffi::c_int
    {
        'port_c_scope_46047: {
            if myid == Host_ID {
                'port_c_scope_46059: {
                    printf(
                        b"The Zeeman term for orbital is supported in case of scf.Hubbard.Occupation=dual.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Zeeman_NCO_switch == 1 as ::core::ffi::c_int
        && CGlobals::SO_switch == 0 as ::core::ffi::c_int
    {
        'port_c_scope_46010: {
            if myid == Host_ID {
                'port_c_scope_46022: {
                    printf(
                        b"The Zeeman term for orbital moment is not supported without the SO term.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_double(
        b"scf.NC.Mag.Field.Orbital\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Mag_Field_Orbital,
        0.0f64,
    );
    CGlobals::Mag_Field_Orbital = CGlobals::Mag_Field_Orbital / (2.35051742f64 * 100000.0f64);
    if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
        CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 1 as ::core::ffi::c_int {
        CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
        && CGlobals::SO_switch == 0 as ::core::ffi::c_int
    {
        CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        CGlobals::List_YOUSO[5 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    }
    i_vec2[0 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_vec2[1 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    i_vec2[2 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    input_intv(
        b"scf.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::Kspace_grid1 = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::Kspace_grid2 = i_vec[1 as ::core::ffi::c_int as usize];
    CGlobals::Kspace_grid3 = i_vec[2 as ::core::ffi::c_int as usize];
    if CGlobals::Kspace_grid1 <= 0 as ::core::ffi::c_int {
        'port_c_scope_45861: {
            if myid == Host_ID {
                printf(
                    b"Kspace_grid1 should be over 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Kspace_grid2 <= 0 as ::core::ffi::c_int {
        'port_c_scope_45836: {
            if myid == Host_ID {
                printf(
                    b"Kspace_grid2 should be over 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Kspace_grid3 <= 0 as ::core::ffi::c_int {
        'port_c_scope_45811: {
            if myid == Host_ID {
                printf(
                    b"Kspace_grid3 should be over 1\n\0" as *const u8 as *const ::core::ffi::c_char,
                );
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Solver != 3 as ::core::ffi::c_int && CGlobals::Solver != 4 as ::core::ffi::c_int {
        'port_c_scope_45755: {
            CGlobals::List_YOUSO[27 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[28 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[29 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_45756: {
            CGlobals::List_YOUSO[27 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid1;
            CGlobals::List_YOUSO[28 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid2;
            CGlobals::List_YOUSO[29 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid3;
        }
    }
    if CGlobals::CWF_Calc != 0
        && (CGlobals::Kspace_grid1 % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            || CGlobals::Kspace_grid2 % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int
            || CGlobals::Kspace_grid3 % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int)
    {
        'port_c_scope_45708: {
            if myid == Host_ID {
                'port_c_scope_45720: {
                    printf(
                        b"In case of CWF.Calc='on', Kspace_grid should be odd.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::PeriodicGamma_flag = 0 as ::core::ffi::c_int;
    if CGlobals::Solver == 3 as ::core::ffi::c_int
        && CGlobals::Kspace_grid1 == 1 as ::core::ffi::c_int
        && CGlobals::Kspace_grid2 == 1 as ::core::ffi::c_int
        && CGlobals::Kspace_grid3 == 1 as ::core::ffi::c_int
    {
        'port_c_scope_45658: {
            CGlobals::PeriodicGamma_flag = 1 as ::core::ffi::c_int;
            CGlobals::Solver = 2 as ::core::ffi::c_int;
            if myid == Host_ID {
                'port_c_scope_45663: {
                    printf(
                        b"When only the gamma point is considered, the eigenvalue solver is changed to 'Cluster' with the periodic boundary condition.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    input_double(
        b"scf.ElectronicTemperature\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::E_Temp,
        300.0f64,
    );
    CGlobals::E_Temp = CGlobals::E_Temp / eV2Hartree;
    CGlobals::Original_E_Temp = CGlobals::E_Temp;
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Simple\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"RMM-DIIS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"GR-Pulay\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"Kerker\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"RMM-DIISK\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[4 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    s_vec[5 as ::core::ffi::c_int as usize] =
        b"RMM-DIISH\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[5 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    s_vec[6 as ::core::ffi::c_int as usize] =
        b"RMM-ADIIS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[6 as ::core::ffi::c_int as usize] = 6 as ::core::ffi::c_int;
    s_vec[7 as ::core::ffi::c_int as usize] =
        b"RMM-DIISV\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[7 as ::core::ffi::c_int as usize] = 7 as ::core::ffi::c_int;
    input_string2int(
        b"scf.Mixing.Type\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Mixing_switch,
        8 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if (CGlobals::Mixing_switch == 5 as ::core::ffi::c_int
        || CGlobals::Mixing_switch == 7 as ::core::ffi::c_int)
        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_45478: {
            if myid == Host_ID {
                'port_c_scope_45490: {
                    printf(
                        b"RMM-DIISH and RMM-DIISV are not compatible with orbital optimization.\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_double(
        b"scf.Init.Mixing.Weight\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Mixing_weight,
        0.3f64,
    );
    input_double(
        b"scf.Min.Mixing.Weight\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Min_Mixing_weight,
        0.001f64,
    );
    input_double(
        b"scf.Max.Mixing.Weight\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Max_Mixing_weight,
        0.4f64,
    );
    input_double(
        b"scf.Kerker.factor\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Kerker_factor,
        -1.0f64,
    );
    input_int(
        b"scf.Mixing.History\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Num_Mixing_pDM,
        5 as ::core::ffi::c_int,
    );
    input_int(
        b"scf.Mixing.StartPulay\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Pulay_SCF,
        6 as ::core::ffi::c_int,
    );
    CGlobals::Pulay_SCF_original = CGlobals::Pulay_SCF;
    input_int(
        b"scf.Mixing.EveryPulay\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::EveryPulay_SCF,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"scf.ExtCharge.History\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Extrapolated_Charge_History,
        3 as ::core::ffi::c_int,
    );
    if CGlobals::Pulay_SCF < 4 as ::core::ffi::c_int
        && CGlobals::Mixing_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_45374: {
            if myid == Host_ID {
                'port_c_scope_45386: {
                    printf(
                        b"For RMM-DIIS, scf.Mixing.StartPulay should be set to larger than 3.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_logical(
        b"scf.Mixing.Control.Temp\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SCF_Control_Temp,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::Mixing_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_45208: {
            CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::Mixing_switch == 1 as ::core::ffi::c_int
        || CGlobals::Mixing_switch == 2 as ::core::ffi::c_int
        || CGlobals::Mixing_switch == 6 as ::core::ffi::c_int
    {
        'port_c_scope_45211: {
            CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] =
                CGlobals::Num_Mixing_pDM + 2 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] =
                CGlobals::Num_Mixing_pDM + 3 as ::core::ffi::c_int;
        }
    } else if CGlobals::Mixing_switch == 3 as ::core::ffi::c_int {
        'port_c_scope_45214: {
            CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
        }
    } else if CGlobals::Mixing_switch == 4 as ::core::ffi::c_int {
        'port_c_scope_45217: {
            CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] =
                CGlobals::Num_Mixing_pDM + 2 as ::core::ffi::c_int;
        }
    } else if CGlobals::Mixing_switch == 5 as ::core::ffi::c_int {
        'port_c_scope_45220: {
            CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[39 as ::core::ffi::c_int as usize] =
                CGlobals::Num_Mixing_pDM + 3 as ::core::ffi::c_int;
        }
    } else if CGlobals::Mixing_switch == 7 as ::core::ffi::c_int {
        'port_c_scope_45223: {
            CGlobals::List_YOUSO[16 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[38 as ::core::ffi::c_int as usize] =
                CGlobals::Num_Mixing_pDM + 2 as ::core::ffi::c_int;
        }
    }
    input_double(
        b"scf.criterion\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SCF_Criterion,
        1.0e-6f64,
    );
    if CGlobals::SCF_Criterion < 0.0f64 {
        'port_c_scope_45183: {
            printf(
                b"SCF_Criterion=%10.9f should be larger than 0.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::SCF_Criterion,
            );
            po += 1;
        }
    }
    input_double(
        b"scf.system.charge\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::system_charge,
        0.0f64,
    );
    r_vec[0 as ::core::ffi::c_int as usize] = 1.0e+9f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 1.0e+9f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 1.0e+9f64;
    input_doublev(
        b"scf.fixed.grid\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::scf_fixed_origin as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    TRAN_Input_std(
        CGlobals::mpi_comm_level1,
        CGlobals::Solver,
        CGlobals::SpinP_switch,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        kB,
        eV2Hartree,
        CGlobals::E_Temp,
        &raw mut output_hks,
    );
    input_logical(
        b"CDDF.start\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_on,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"CDDF.FWHM\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_FWHM,
        0.2f64,
    );
    input_double(
        b"CDDF.maximum_energy\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_max_eV,
        10.0f64,
    );
    input_double(
        b"CDDF.minimum_energy\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_min_eV,
        0.0f64,
    );
    input_double(
        b"CDDF.additional_maximum_energy\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_AddMaxE,
        0.0f64,
    );
    input_int(
        b"CDDF.frequency.grid.total_number\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_freq_grid_number,
        10000 as ::core::ffi::c_int,
    );
    input_logical(
        b"CDDF.analysis\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_analysis,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"CDDF.analysis.energy\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_analysis_energy,
        3.0f64,
    );
    input_double(
        b"CDDF.analysis.cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_analysis_cutoff,
        10.0f64,
    );
    input_int(
        b"CDDF.approach\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_approach,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"CDDF.shift_ChemP\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_Shift_ChemP,
        0.0f64,
    );
    CGlobals::CDDF_Shift_ChemP /= eV2Hartree;
    i_vec2[0 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid1;
    i_vec2[1 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid2;
    i_vec2[2 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid3;
    input_intv(
        b"CDDF.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    CGlobals::CDDF_Kspace_grid1 = i_vec[0 as ::core::ffi::c_int as usize];
    CGlobals::CDDF_Kspace_grid2 = i_vec[1 as ::core::ffi::c_int as usize];
    CGlobals::CDDF_Kspace_grid3 = i_vec[2 as ::core::ffi::c_int as usize];
    if CGlobals::Kspace_grid1 == 1 as ::core::ffi::c_int
        && CGlobals::Kspace_grid2 == 1 as ::core::ffi::c_int
        && CGlobals::Kspace_grid3 == 1 as ::core::ffi::c_int
        && (CGlobals::CDDF_Kspace_grid1 != 1 as ::core::ffi::c_int
            || CGlobals::CDDF_Kspace_grid2 != 1 as ::core::ffi::c_int
            || CGlobals::CDDF_Kspace_grid3 != 1 as ::core::ffi::c_int)
    {
        'port_c_scope_44895: {
            if myid == Host_ID {
                'port_c_scope_44907: {
                    printf(
                        b"You want to 'Cluster' calculation for SCF, but 'Band' calculation for CDDF calculation.\n \0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"This is not allowed. Please use the same solver.\n \0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"For this purpose, scf.Kgrid or CDDF.Kgrid can be changed.\n \0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_int(
        b"CDDF.printk\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CDDF_printk,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::CDDF_printk < 0 as ::core::ffi::c_int {
        CGlobals::CDDF_printk =
            CGlobals::CDDF_Kspace_grid1 * CGlobals::CDDF_Kspace_grid2 * CGlobals::CDDF_Kspace_grid3
                / 100 as ::core::ffi::c_int;
    }
    if CGlobals::CDDF_Kspace_grid1 == 1 as ::core::ffi::c_int
        && CGlobals::CDDF_Kspace_grid2 == 1 as ::core::ffi::c_int
        && CGlobals::CDDF_Kspace_grid3 == 1 as ::core::ffi::c_int
        && (CGlobals::Kspace_grid1 != 1 as ::core::ffi::c_int
            || CGlobals::Kspace_grid2 != 1 as ::core::ffi::c_int
            || CGlobals::Kspace_grid3 != 1 as ::core::ffi::c_int)
    {
        'port_c_scope_44800: {
            if myid == Host_ID {
                'port_c_scope_44812: {
                    printf(
                        b"You want to 'Band' calculation for SCF, but 'Cluster' calculation for CDDF calculation.\n \0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"This is not allowed. Please use the same solver.\n \0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"For this purpose, scf.Kgrid or CDDF.Kgrid can be changed.\n \0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"on1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"on2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"on3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"on4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    input_string2int(
        b"ESM.switch\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ESM_switch,
        5 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"ESM.wall.switch\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ESM_wall_switch,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"x\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"y\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"z\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"ESM.direction\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ESM_direction,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    match CGlobals::ESM_direction {
        1 => {
            CGlobals::iESM[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::iESM[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            CGlobals::iESM[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
        }
        2 => {
            CGlobals::iESM[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            CGlobals::iESM[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            CGlobals::iESM[3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
        3 => {
            CGlobals::iESM[1 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
            CGlobals::iESM[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::iESM[3 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
        }
        _ => {}
    }
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_44266: {
            if CGlobals::ESM_switch == 1 as ::core::ffi::c_int {
                'port_c_scope_44269: {
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"   Effective Screening Medium (ESM) method calculation     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    The following calc. is implemented with ESM method.    \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    Boundary condition = Vacuum|Vacuum|Vacuum              \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"        Copyright (C), 2011-2026, T.Ohwaki and M.Otani     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            } else if CGlobals::ESM_switch == 2 as ::core::ffi::c_int {
                'port_c_scope_44272: {
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"   Effective Screening Medium (ESM) method calculation     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    The following calc. is implemented with ESM method.    \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    Boundary condition = Metal|Vacuum|Metal                \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"        Copyright (C), 2011-2026, T.Ohwaki and M.Otani     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            } else if CGlobals::ESM_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_44275: {
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"   Effective Screening Medium (ESM) method calculation     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    The following calc. is implemented with ESM method.    \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    Boundary condition = Vacuum|Vacuum|Metal               \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"        Copyright (C), 2011-2026, T.Ohwaki and M.Otani     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            } else if CGlobals::ESM_switch == 4 as ::core::ffi::c_int {
                'port_c_scope_44278: {
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"   Effective Screening Medium (ESM) method calculation     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    The following calc. is implemented with ESM method.    \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"    Boundary condition = Metal|Vacuum|Metal                \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                         plus Uniform electric field       \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"                                                           \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"        Copyright (C), 2011-2026, T.Ohwaki and M.Otani     \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"********************************************************** \n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
            }
        }
    }
    input_double(
        b"ESM.potential.diff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::V_ESM,
        0.0f64,
    );
    CGlobals::V_ESM = CGlobals::V_ESM / eV2Hartree;
    if CGlobals::ESM_switch != 0 as ::core::ffi::c_int
        && CGlobals::ESM_switch != 4 as ::core::ffi::c_int
        && 1.0e-13f64 < fabs(CGlobals::V_ESM)
    {
        'port_c_scope_44211: {
            if myid == Host_ID {
                'port_c_scope_44223: {
                    printf(
                        b"<ESM:Warning> Non-zero ESM.ElectricField is not valid except for on4.\n\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_double(
        b"ESM.wall.position\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ESM_wall_position,
        1.0f64,
    );
    CGlobals::ESM_wall_position /= BohrR;
    if CGlobals::ESM_wall_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_44135: {
            if CGlobals::ESM_wall_position < 0.0f64 {
                'port_c_scope_44168: {
                    if myid == Host_ID {
                        'port_c_scope_44180: {
                            printf(
                                b"<ESM:Warning> ESM.wall.position must be positive.\n\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            input_double(
                b"ESM.wall.height\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::ESM_wall_height,
                100.0f64,
            );
            CGlobals::ESM_wall_height /= eV2Hartree;
            input_double(
                b"ESM.buffer.range\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::ESM_buffer_range,
                10.0f64,
            );
            CGlobals::ESM_buffer_range /= BohrR;
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    CGlobals::Arti_Force = 0 as ::core::ffi::c_int;
    input_string2int(
        b"MD.Artificial_Force\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Arti_Force,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_double(
        b"MD.Artificial_Grad\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Arti_Grad,
        0.0f64,
    );
    if myid == Host_ID
        && CGlobals::Arti_Force == 1 as ::core::ffi::c_int
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_44016: {
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
            printf(
                b"##################################################### \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"##                                                 ## \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"## An artificial force is imposed on the 1st atom. ## \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"##  * Gradient = %12.9f (Hartree/Bohr)                \n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::Arti_Grad,
            );
            printf(
                b"##                                                 ## \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"##################################################### \n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    input_logical(
        b"geoopt.restart\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::GeoOpt_RestartFromFile,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"scf.Exc0.correction.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Exc0_correction_flag,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"scf.Num.Leb.Grid\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Num_Leb_Grid,
        590 as ::core::ffi::c_int,
    );
    if CGlobals::Solver != 4 as ::core::ffi::c_int {
        'port_c_scope_40587: {
            input_int(
                b"Atoms.Number\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::atomnum,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::atomnum <= 0 as ::core::ffi::c_int {
                'port_c_scope_43967: {
                    printf(
                        b"Atoms.Number may be wrong.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            CGlobals::List_YOUSO[1 as ::core::ffi::c_int as usize] =
                CGlobals::atomnum + 1 as ::core::ffi::c_int;
            Allocate_Arrays(1 as ::core::ffi::c_int);
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[2 as ::core::ffi::c_int as usize] =
                b"FRAC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            input_string2int(
                b"Atoms.SpeciesAndCoordinates.Unit\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::coordinates_unit,
                3 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
            fp = input_find(
                b"<Atoms.SpeciesAndCoordinates\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_42980: {
                    'port_c_scope_42981: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_43010: {
                                fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
                                if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                                    'port_c_scope_43231: {
                                        sscanf(
                                            &raw mut buf as *mut ::core::ffi::c_char,
                                            b"%i %s %lf %lf %lf %lf %lf %lf %lf %lf %lf %d %s\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut j,
                                            &raw mut Species as *mut ::core::ffi::c_char,
                                            (*CGlobals::Gxyz.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            (*CGlobals::Gxyz.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            (*CGlobals::Gxyz.offset(i as isize))
                                                .offset(3 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::InitN_USpin.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::InitN_DSpin.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::Angle0_Spin.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::Angle1_Spin.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::Angle0_Orbital.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::Angle1_Orbital.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::Constraint_SpinAngle.offset(i as isize)
                                                as *mut ::core::ffi::c_int,
                                            &raw mut OrbPol as *mut ::core::ffi::c_char,
                                        );
                                        if fabs(*CGlobals::Angle0_Spin.offset(i as isize))
                                            < 1.0e-10f64
                                        {
                                            'port_c_scope_43756: {
                                                *CGlobals::Angle0_Spin.offset(i as isize) =
                                                    *CGlobals::Angle0_Spin.offset(i as isize)
                                                        + rnd(1.0e-5f64);
                                            }
                                        }
                                        *CGlobals::Angle0_Spin.offset(i as isize) = PI
                                            * *CGlobals::Angle0_Spin.offset(i as isize)
                                            / 180.0f64
                                            + rnd(1.0e-10f64);
                                        *CGlobals::Angle1_Spin.offset(i as isize) = PI
                                            * *CGlobals::Angle1_Spin.offset(i as isize)
                                            / 180.0f64
                                            + rnd(1.0e-10f64);
                                        *CGlobals::InitAngle0_Spin.offset(i as isize) =
                                            *CGlobals::Angle0_Spin.offset(i as isize);
                                        *CGlobals::InitAngle1_Spin.offset(i as isize) =
                                            *CGlobals::Angle1_Spin.offset(i as isize);
                                        if fabs(*CGlobals::Angle0_Orbital.offset(i as isize))
                                            < 1.0e-10f64
                                        {
                                            'port_c_scope_43658: {
                                                *CGlobals::Angle0_Orbital.offset(i as isize) =
                                                    *CGlobals::Angle0_Orbital.offset(i as isize)
                                                        + rnd(1.0e-5f64);
                                            }
                                        }
                                        *CGlobals::Angle0_Orbital.offset(i as isize) = PI
                                            * *CGlobals::Angle0_Orbital.offset(i as isize)
                                            / 180.0f64;
                                        *CGlobals::Angle1_Orbital.offset(i as isize) = PI
                                            * *CGlobals::Angle1_Orbital.offset(i as isize)
                                            / 180.0f64;
                                        *CGlobals::InitAngle0_Orbital.offset(i as isize) =
                                            *CGlobals::Angle0_Orbital.offset(i as isize);
                                        *CGlobals::InitAngle1_Orbital.offset(i as isize) =
                                            *CGlobals::Angle1_Orbital.offset(i as isize);
                                        if *CGlobals::InitN_USpin.offset(i as isize)
                                            - *CGlobals::InitN_DSpin.offset(i as isize)
                                            < 0.0f64
                                        {
                                            'port_c_scope_43300: {
                                                mx =
                                                    -sin(*CGlobals::InitAngle0_Spin
                                                        .offset(i as isize))
                                                        * cos(*CGlobals::InitAngle1_Spin
                                                            .offset(i as isize));
                                                my =
                                                    -sin(*CGlobals::InitAngle0_Spin
                                                        .offset(i as isize))
                                                        * sin(*CGlobals::InitAngle1_Spin
                                                            .offset(i as isize));
                                                mz =
                                                    -cos(*CGlobals::InitAngle0_Spin
                                                        .offset(i as isize));
                                                xyz2spherical(
                                                    mx,
                                                    my,
                                                    mz,
                                                    0.0f64,
                                                    0.0f64,
                                                    0.0f64,
                                                    &raw mut S_coordinate
                                                        as *mut ::core::ffi::c_double,
                                                );
                                                *CGlobals::Angle0_Spin.offset(i as isize) =
                                                    S_coordinate[1 as ::core::ffi::c_int as usize];
                                                *CGlobals::Angle1_Spin.offset(i as isize) =
                                                    S_coordinate[2 as ::core::ffi::c_int as usize];
                                                *CGlobals::InitAngle0_Spin.offset(i as isize) =
                                                    *CGlobals::Angle0_Spin.offset(i as isize);
                                                *CGlobals::InitAngle1_Spin.offset(i as isize) =
                                                    *CGlobals::Angle1_Spin.offset(i as isize);
                                                tmp = *CGlobals::InitN_USpin.offset(i as isize);
                                                *CGlobals::InitN_USpin.offset(i as isize) =
                                                    *CGlobals::InitN_DSpin.offset(i as isize);
                                                *CGlobals::InitN_DSpin.offset(i as isize) = tmp;
                                                mx = -sin(*CGlobals::InitAngle0_Orbital
                                                    .offset(i as isize))
                                                    * cos(*CGlobals::InitAngle1_Orbital
                                                        .offset(i as isize));
                                                my = -sin(*CGlobals::InitAngle0_Orbital
                                                    .offset(i as isize))
                                                    * sin(*CGlobals::InitAngle1_Orbital
                                                        .offset(i as isize));
                                                mz = -cos(*CGlobals::InitAngle0_Orbital
                                                    .offset(i as isize));
                                                xyz2spherical(
                                                    mx,
                                                    my,
                                                    mz,
                                                    0.0f64,
                                                    0.0f64,
                                                    0.0f64,
                                                    &raw mut S_coordinate
                                                        as *mut ::core::ffi::c_double,
                                                );
                                                *CGlobals::Angle0_Orbital.offset(i as isize) =
                                                    S_coordinate[1 as ::core::ffi::c_int as usize];
                                                *CGlobals::Angle1_Orbital.offset(i as isize) =
                                                    S_coordinate[2 as ::core::ffi::c_int as usize];
                                                *CGlobals::InitAngle0_Orbital.offset(i as isize) =
                                                    *CGlobals::Angle0_Orbital.offset(i as isize);
                                                *CGlobals::InitAngle1_Orbital.offset(i as isize) =
                                                    *CGlobals::Angle1_Orbital.offset(i as isize);
                                            }
                                        }
                                    }
                                } else {
                                    'port_c_scope_43232: {
                                        sscanf(
                                            &raw mut buf as *mut ::core::ffi::c_char,
                                            b"%i %s %lf %lf %lf %lf %lf %s\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut j,
                                            &raw mut Species as *mut ::core::ffi::c_char,
                                            (*CGlobals::Gxyz.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            (*CGlobals::Gxyz.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            (*CGlobals::Gxyz.offset(i as isize))
                                                .offset(3 as ::core::ffi::c_int as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::InitN_USpin.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            CGlobals::InitN_DSpin.offset(i as isize)
                                                as *mut ::core::ffi::c_double,
                                            &raw mut OrbPol as *mut ::core::ffi::c_char,
                                        );
                                    }
                                }
                                *CGlobals::WhatSpecies.offset(i as isize) =
                                    Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int {
                                    *CGlobals::OrbPol_flag.offset(i as isize) =
                                        OrbPol2int(&raw mut OrbPol as *mut ::core::ffi::c_char);
                                }
                                if i != j {
                                    'port_c_scope_43050: {
                                        printf(
                                            b"Format error of the sequential number %i in <Atoms.SpeciesAndCoordinates\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            j,
                                        );
                                        po += 1;
                                    }
                                }
                                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                    'port_c_scope_43018: {
                                        printf(
                                            b"<Input_std>  ct_AN=%2d WhatSpecies=%2d USpin=%7.4f DSpin=%7.4f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            i,
                                            *CGlobals::WhatSpecies.offset(i as isize),
                                            *CGlobals::InitN_USpin.offset(i as isize),
                                            *CGlobals::InitN_DSpin.offset(i as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    ungetc('\n' as i32, fp);
                    if input_last(
                        b"Atoms.SpeciesAndCoordinates>\0" as *const u8
                            as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_42985: {
                            printf(
                                b"Format error for Atoms.SpeciesAndCoordinates\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            if CGlobals::coordinates_unit == 0 as ::core::ffi::c_int {
                'port_c_scope_42899: {
                    'port_c_scope_42900: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_42904: {
                                *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::Gxyz
                                    .offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::Gxyz
                                    .offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                    / BohrR;
                                *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize) = *(*CGlobals::Gxyz
                                    .offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                    / BohrR;
                            }
                            i += 1;
                        }
                    }
                }
            }
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            input_string2int(
                b"Atoms.UnitVectors.Unit\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::unitvector_unit,
                2 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
            fp = input_find(b"<Atoms.Unitvectors\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_41276: {
                    'port_c_scope_42260: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_42803: {
                                fscanf(
                                    fp,
                                    b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut CGlobals::tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::tv
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"Atoms.Unitvectors>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_42785: {
                            printf(
                                b"Format error for Atoms.Unitvectors\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                    if CGlobals::unitvector_unit == 0 as ::core::ffi::c_int {
                        'port_c_scope_42705: {
                            'port_c_scope_42706: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_42710: {
                                        CGlobals::tv[i as usize]
                                            [1 as ::core::ffi::c_int as usize] = CGlobals::tv
                                            [i as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            / BohrR;
                                        CGlobals::tv[i as usize]
                                            [2 as ::core::ffi::c_int as usize] = CGlobals::tv
                                            [i as usize]
                                            [2 as ::core::ffi::c_int as usize]
                                            / BohrR;
                                        CGlobals::tv[i as usize]
                                            [3 as ::core::ffi::c_int as usize] = CGlobals::tv
                                            [i as usize]
                                            [3 as ::core::ffi::c_int as usize]
                                            / BohrR;
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    if output_hks == 1 as ::core::ffi::c_int {
                        'port_c_scope_42526: {
                            if CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [1 as ::core::ffi::c_int as usize]
                                < 0.0f64
                                || CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [2 as ::core::ffi::c_int as usize]
                                    < 0.0f64
                                || CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                    [3 as ::core::ffi::c_int as usize]
                                    < 0.0f64
                                || 1.0e-12f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [2 as ::core::ffi::c_int as usize],
                                    )
                                || 1.0e-12f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize]
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [3 as ::core::ffi::c_int as usize],
                                    )
                                || 1.0e-12f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [3 as ::core::ffi::c_int as usize]
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [1 as ::core::ffi::c_int as usize],
                                    )
                            {
                                'port_c_scope_42529: {
                                    if myid == Host_ID {
                                        'port_c_scope_42541: {
                                            printf(
                                                b"The a-axis of the unit cell of leads used for the NEGF calculation\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"must be x, y, or, z-axis in the cartesian coordinate.\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"The following a-axis will be accepted:\n\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b" ax   0.0  0.0\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"       or\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b" 0.0  ay   0.0\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"       or\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b" 0.0  0.0  az\n\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"where ax, ay, and az must be POSITIVE.\n\n\0"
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
                    }
                    if CGlobals::ESM_switch != 0 as ::core::ffi::c_int {
                        'port_c_scope_42266: {
                            if CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                [CGlobals::iESM[1 as ::core::ffi::c_int as usize] as usize]
                                < 0.0f64
                                || 1.0e-13f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [CGlobals::iESM[2 as ::core::ffi::c_int as usize]
                                                as usize],
                                    )
                                || 1.0e-13f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [CGlobals::iESM[3 as ::core::ffi::c_int as usize]
                                                as usize],
                                    )
                                || 1.0e-13f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [CGlobals::iESM[1 as ::core::ffi::c_int as usize]
                                                as usize]
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [CGlobals::iESM[2 as ::core::ffi::c_int as usize]
                                                    as usize],
                                    )
                                || 1.0e-13f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [CGlobals::iESM[2 as ::core::ffi::c_int as usize]
                                                as usize]
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [CGlobals::iESM[3 as ::core::ffi::c_int as usize]
                                                    as usize],
                                    )
                                || 1.0e-13f64
                                    < fabs(
                                        CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                            [CGlobals::iESM[3 as ::core::ffi::c_int as usize]
                                                as usize]
                                            * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                [CGlobals::iESM[1 as ::core::ffi::c_int as usize]
                                                    as usize],
                                    )
                            {
                                'port_c_scope_42340: {
                                    if myid == Host_ID {
                                        'port_c_scope_42352: {
                                            printf(
                                                b"<ESM:Warning>\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"The a-axis of the unit cell used for the ESM calculation\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"must be parallel to surface normal axis,\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"where its component must be POSITIVE.\n\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                    MPI_Finalize();
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                            if 1.0e-13f64
                                < fabs(
                                    CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                        [CGlobals::iESM[1 as ::core::ffi::c_int as usize] as usize],
                                )
                                || 1.0e-13f64
                                    < fabs(
                                        CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                            [CGlobals::iESM[1 as ::core::ffi::c_int as usize]
                                                as usize],
                                    )
                            {
                                'port_c_scope_42270: {
                                    if myid == Host_ID {
                                        'port_c_scope_42282: {
                                            printf(
                                                b"<ESM:Warning>\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"The b- and c-axes of the unit cell used for the ESM calculation\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                            );
                                            printf(
                                                b"must be orthogonal to the a-axis.\n\n\0"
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
                    }
                }
            } else {
                'port_c_scope_41277: {
                    if CGlobals::ESM_switch != 0 as ::core::ffi::c_int {
                        'port_c_scope_42235: {
                            if myid == Host_ID {
                                'port_c_scope_42247: {
                                    printf(
                                        b"<ESM:Warning> A unit cell must be specified in the ESM calculation.\n\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                    if CGlobals::Solver == 3 as ::core::ffi::c_int {
                        'port_c_scope_42208: {
                            if myid == Host_ID {
                                'port_c_scope_42220: {
                                    printf(
                                        b"You have to give a unit cell for the band calc.\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                    if CGlobals::coordinates_unit == 2 as ::core::ffi::c_int {
                        'port_c_scope_42182: {
                            if myid == Host_ID {
                                'port_c_scope_42194: {
                                    printf(
                                        b"You have to give a unit cell in case of use of fractional coordinates.\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                    Set_Cluster_UnitCell(
                        &raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4],
                        CGlobals::unitvector_unit,
                    );
                    Determine_Cell_from_ECutoff(
                        &raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4],
                        CGlobals::Grid_Ecut + 0.001f64,
                    );
                }
            }
            if CGlobals::coordinates_unit == 2 as ::core::ffi::c_int {
                'port_c_scope_40609: {
                    'port_c_scope_40610: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_40935: {
                                'port_c_scope_40936: {
                                    k = 1 as ::core::ffi::c_int;
                                    while k <= 3 as ::core::ffi::c_int {
                                        'port_c_scope_40940: {
                                            itmp = *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset(k as isize)
                                                as ::core::ffi::c_int;
                                            if 1.0f64
                                                < *(*CGlobals::Gxyz.offset(i as isize))
                                                    .offset(k as isize)
                                            {
                                                'port_c_scope_40944: {
                                                    if CGlobals::ESM_switch
                                                        != 0 as ::core::ffi::c_int
                                                        && k == CGlobals::ESM_direction
                                                    {
                                                        'port_c_scope_41178: {
                                                            if myid == Host_ID {
                                                                'port_c_scope_41190: {
                                                                    printf(
                                                                        b"<ESM:Warning>\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                    printf(
                                                                        b"The fractional coordinate of a-axis for atom %d = %16.9f \n\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        i,
                                                                        *(*CGlobals::Gxyz.offset(i as isize)).offset(k as isize),
                                                                    );
                                                                    printf(
                                                                        b"The fractional coordinate of a-axis should be kept within 0 to 1 in the ESM calculation.\n\n\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                            }
                                                            MPI_Finalize();
                                                            exit(0 as ::core::ffi::c_int);
                                                        }
                                                    }
                                                    if CGlobals::GeoOpt_RestartFromFile
                                                        == 0 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_41103: {
                                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                                .offset(k as isize) =
                                                                *(*CGlobals::Gxyz
                                                                    .offset(i as isize))
                                                                .offset(k as isize)
                                                                    - itmp as ::core::ffi::c_double;
                                                            if myid == Host_ID {
                                                                'port_c_scope_41107: {
                                                                    if k == 1 as ::core::ffi::c_int
                                                                    {
                                                                        printf(
                                                                            b"The fractional coordinate of a-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            i,
                                                                        );
                                                                    }
                                                                    if k == 2 as ::core::ffi::c_int
                                                                    {
                                                                        printf(
                                                                            b"The fractional coordinate of b-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            i,
                                                                        );
                                                                    }
                                                                    if k == 3 as ::core::ffi::c_int
                                                                    {
                                                                        printf(
                                                                            b"The fractional coordinate of c-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            i,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            } else if *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset(k as isize)
                                                < 0.0f64
                                            {
                                                'port_c_scope_40947: {
                                                    if CGlobals::ESM_switch
                                                        != 0 as ::core::ffi::c_int
                                                        && k == CGlobals::ESM_direction
                                                    {
                                                        'port_c_scope_41032: {
                                                            if myid == Host_ID {
                                                                'port_c_scope_41044: {
                                                                    printf(
                                                                        b"<ESM:Warning>\n\0" as *const u8
                                                                            as *const ::core::ffi::c_char,
                                                                    );
                                                                    printf(
                                                                        b"The fractional coordinate of a-axis for atom %d = %16.9f \n\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                        i,
                                                                        *(*CGlobals::Gxyz.offset(i as isize)).offset(k as isize),
                                                                    );
                                                                    printf(
                                                                        b"The fractional coordinate of a-axis should be kept within 0 to 1 in the ESM calculation.\n\n\0"
                                                                            as *const u8 as *const ::core::ffi::c_char,
                                                                    );
                                                                }
                                                            }
                                                            MPI_Finalize();
                                                            exit(0 as ::core::ffi::c_int);
                                                        }
                                                    }
                                                    if CGlobals::GeoOpt_RestartFromFile
                                                        == 0 as ::core::ffi::c_int
                                                    {
                                                        'port_c_scope_40951: {
                                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                                .offset(k as isize) =
                                                                *(*CGlobals::Gxyz
                                                                    .offset(i as isize))
                                                                .offset(k as isize)
                                                                    + (abs(itmp)
                                                                        + 1 as ::core::ffi::c_int)
                                                                        as ::core::ffi::c_double;
                                                            if myid == Host_ID {
                                                                'port_c_scope_40955: {
                                                                    if k == 1 as ::core::ffi::c_int
                                                                    {
                                                                        printf(
                                                                            b"The fractional coordinate of a-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            i,
                                                                        );
                                                                    }
                                                                    if k == 2 as ::core::ffi::c_int
                                                                    {
                                                                        printf(
                                                                            b"The fractional coordinate of b-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            i,
                                                                        );
                                                                    }
                                                                    if k == 3 as ::core::ffi::c_int
                                                                    {
                                                                        printf(
                                                                            b"The fractional coordinate of c-axis for atom %d was translated within the range (0 to 1).\n\0"
                                                                                as *const u8 as *const ::core::ffi::c_char,
                                                                            i,
                                                                        );
                                                                    }
                                                                }
                                                            }
                                                        }
                                                    }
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
                    if 1.0e+8f64 < CGlobals::scf_fixed_origin[0 as ::core::ffi::c_int as usize]
                        && 1.0e+8f64 < CGlobals::scf_fixed_origin[1 as ::core::ffi::c_int as usize]
                        && 1.0e+8f64 < CGlobals::scf_fixed_origin[2 as ::core::ffi::c_int as usize]
                    {
                        'port_c_scope_40851: {
                            CGlobals::scf_fixed_origin[0 as ::core::ffi::c_int as usize] = 0.0f64;
                            CGlobals::scf_fixed_origin[1 as ::core::ffi::c_int as usize] = 0.0f64;
                            CGlobals::scf_fixed_origin[2 as ::core::ffi::c_int as usize] = 0.0f64;
                            tmpx = 0.0f64;
                            tmpy = 0.0f64;
                            tmpz = 0.0f64;
                        }
                    } else {
                        'port_c_scope_40852: {
                            tmpx = CGlobals::scf_fixed_origin[0 as ::core::ffi::c_int as usize];
                            tmpy = CGlobals::scf_fixed_origin[1 as ::core::ffi::c_int as usize];
                            tmpz = CGlobals::scf_fixed_origin[2 as ::core::ffi::c_int as usize];
                        }
                    }
                    'port_c_scope_40612: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_40616: {
                                x = *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [1 as ::core::ffi::c_int as usize]
                                    + *(*CGlobals::Gxyz.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                    + *(*CGlobals::Gxyz.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                            [1 as ::core::ffi::c_int as usize]
                                    + tmpx;
                                y = *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [2 as ::core::ffi::c_int as usize]
                                    + *(*CGlobals::Gxyz.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize]
                                    + *(*CGlobals::Gxyz.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                            [2 as ::core::ffi::c_int as usize]
                                    + tmpy;
                                z = *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                        [3 as ::core::ffi::c_int as usize]
                                    + *(*CGlobals::Gxyz.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                                            [3 as ::core::ffi::c_int as usize]
                                    + *(*CGlobals::Gxyz.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                                            [3 as ::core::ffi::c_int as usize]
                                    + tmpz;
                                *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = x;
                                *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = y;
                                *(*CGlobals::Gxyz.offset(i as isize))
                                    .offset(3 as ::core::ffi::c_int as isize) = z;
                            }
                            i += 1;
                        }
                    }
                }
            }
        }
    }
    'port_c_scope_11159: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_40554: {
                'port_c_scope_40555: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_40559: {
                            CGlobals::tv_velocity[i as usize][j as usize] = 0.0f64;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    fp = input_find(b"<Atoms.Unitvectors.Velocity\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_40459: {
            'port_c_scope_40475: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_40496: {
                        fscanf(
                            fp,
                            b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (&raw mut *(&raw mut CGlobals::tv_velocity
                                as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut CGlobals::tv_velocity
                                as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (&raw mut *(&raw mut CGlobals::tv_velocity
                                as *mut [::core::ffi::c_double; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_double)
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(
                b"Atoms.Unitvectors.Velocity>\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0
            {
                'port_c_scope_40478: {
                    printf(
                        b"Format error for Atoms.Unitvectors.Velocity\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    } else {
        'port_c_scope_40460: {
            TRAN_Input_std_Atoms(CGlobals::mpi_comm_level1, CGlobals::Solver);
        }
    }
    input_logical(
        b"Energy.Decomposition\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Energy_Decomposition_flag,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::Energy_Decomposition_flag == 1 as ::core::ffi::c_int
        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_40420: {
            if myid == Host_ID {
                'port_c_scope_40432: {
                    printf(
                        b"Energy decomposition is not supported for orbital optimization.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Poly\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"Fermi\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"CWF.window.function\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CWF_WindowF_switch,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_logical(
        b"CWF.Dis.vs.H\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CWF_Dis_vs_H,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::CWF_WindowF_switch == 0 as ::core::ffi::c_int {
        'port_c_scope_40161: {
            r_vec[0 as ::core::ffi::c_int as usize] = -1000.0f64;
            r_vec[1 as ::core::ffi::c_int as usize] = -100.0f64;
            r_vec[2 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec[3 as ::core::ffi::c_int as usize] = 3.0f64;
            input_doublev(
                b"CWF.disentangling.Erange\0" as *const u8 as *const ::core::ffi::c_char,
                4 as ::core::ffi::c_int,
                &raw mut CGlobals::CWF_disentangling_Erange as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize] =
                CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize] / eV2Hartree;
            CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize] =
                CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize] / eV2Hartree;
            CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize] =
                CGlobals::CWF_disentangling_Erange[2 as ::core::ffi::c_int as usize] / eV2Hartree;
            CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize] =
                CGlobals::CWF_disentangling_Erange[3 as ::core::ffi::c_int as usize] / eV2Hartree;
        }
    } else if CGlobals::CWF_WindowF_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_40164: {
            r_vec[0 as ::core::ffi::c_int as usize] = -1000.0f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
            input_doublev(
                b"CWF.disentangling.Erange\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut CGlobals::CWF_disentangling_Erange as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize] =
                CGlobals::CWF_disentangling_Erange[0 as ::core::ffi::c_int as usize] / eV2Hartree;
            CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize] =
                CGlobals::CWF_disentangling_Erange[1 as ::core::ffi::c_int as usize] / eV2Hartree;
            r_vec[0 as ::core::ffi::c_int as usize] = 0.3f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 0.3f64;
            input_doublev(
                b"CWF.disentangling.smearing.kBT\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut r_vec2 as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            CGlobals::CWF_disentangling_smearing_kBT0 =
                r_vec2[0 as ::core::ffi::c_int as usize] / eV2Hartree;
            CGlobals::CWF_disentangling_smearing_kBT1 =
                r_vec2[1 as ::core::ffi::c_int as usize] / eV2Hartree;
            input_double(
                b"CWF.disentangling.smearing.bound\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::CWF_disentangling_smearing_bound,
                1.0e-10f64,
            );
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"HO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"AO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"MO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"CWF.Guiding.Orbitals\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CWF_Guiding_Orbital,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int {
        'port_c_scope_39864: {
            fp = input_find(b"<CWF.Guiding.AOs\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_39867: {
                    'port_c_scope_39868: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_40028: {
                                'port_c_scope_40029: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                                        'port_c_scope_40033: {
                                            'port_c_scope_40034: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                                        .offset(l as isize)
                                                {
                                                    'port_c_scope_40038: {
                                                        *(*(*CGlobals::CWF_Guiding_AO
                                                            .offset(i as isize))
                                                        .offset(l as isize))
                                                        .offset(mul as isize) =
                                                            0 as ::core::ffi::c_int;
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
                    'port_c_scope_39869: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_39899: {
                                fscanf(
                                    fp,
                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                );
                                j = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                *CGlobals::CWF_Num_predefined.offset(j as isize) =
                                    0 as ::core::ffi::c_int;
                                'port_c_scope_39903: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= *CGlobals::Spe_MaxL_Basis.offset(j as isize) {
                                        'port_c_scope_39907: {
                                            'port_c_scope_39908: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_Basis.offset(j as isize))
                                                        .offset(l as isize)
                                                {
                                                    'port_c_scope_39912: {
                                                        fscanf(
                                                            fp,
                                                            b"%s %d\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            (*(*CGlobals::CWF_Guiding_AO
                                                                .offset(j as isize))
                                                            .offset(l as isize))
                                                            .offset(mul as isize)
                                                                as *mut ::core::ffi::c_int,
                                                        );
                                                        *CGlobals::CWF_Num_predefined
                                                            .offset(j as isize) +=
                                                            (2 as ::core::ffi::c_int * l
                                                                + 1 as ::core::ffi::c_int)
                                                                * *(*(*CGlobals::CWF_Guiding_AO
                                                                    .offset(j as isize))
                                                                .offset(l as isize))
                                                                .offset(mul as isize);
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
                    if input_last(b"CWF.Guiding.AOs>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_39872: {
                            printf(
                                b"Format error for CWF.Guiding.AOs\n\0" as *const u8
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
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
    {
        'port_c_scope_39422: {
            let mut tmp_array: *mut ::core::ffi::c_int =
                ::core::ptr::null_mut::<::core::ffi::c_int>();
            tmp_array = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<CWF.MO.Grouped.Atoms\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_39724: {
                    'port_c_scope_39725: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_39752: {
                                fscanf(
                                    fp,
                                    b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    tmp_array.offset(i as isize) as *mut ::core::ffi::c_int,
                                );
                                if i != j {
                                    'port_c_scope_39784: {
                                        if myid == Host_ID {
                                            'port_c_scope_39790: {
                                                printf(
                                                    b"Format error for CWF.MO.Grouped.Atoms: atom %d\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    i,
                                                );
                                            }
                                        }
                                        po += 1;
                                    }
                                }
                                if *tmp_array.offset(i as isize) < 0 as ::core::ffi::c_int {
                                    'port_c_scope_39757: {
                                        if myid == Host_ID {
                                            'port_c_scope_39763: {
                                                printf(
                                                    b"Format error for CWF.MO.Grouped.Atoms: values cannot be negative. %d\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    i,
                                                );
                                            }
                                        }
                                        po += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"CWF.MO.Grouped.Atoms>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_39728: {
                            if myid == Host_ID {
                                'port_c_scope_39734: {
                                    printf(
                                        b"Format error for CWF.MO.Grouped.Atoms\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            po += 1;
                        }
                    }
                }
            }
            let mut tmp_flag: *mut ::core::ffi::c_int =
                ::core::ptr::null_mut::<::core::ffi::c_int>();
            tmp_flag = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::atomnum + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_39428: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum {
                    'port_c_scope_39692: {
                        *tmp_flag.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_39429: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_39662: {
                        k = *tmp_array.offset(i as isize) - 1 as ::core::ffi::c_int;
                        let fresh0 = &raw mut *tmp_flag.offset(k as isize);
                        *fresh0 += 1;
                    }
                    i += 1;
                }
            }
            CGlobals::Num_CWF_Grouped_Atoms = 0 as ::core::ffi::c_int;
            'port_c_scope_39431: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum {
                    'port_c_scope_39635: {
                        if (0 as ::core::ffi::c_int) < *tmp_flag.offset(i as isize) {
                            CGlobals::Num_CWF_Grouped_Atoms += 1;
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::CWF_Grouped_Atoms_EachNum = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_CWF_Grouped_Atoms as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_39433: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Num_CWF_Grouped_Atoms {
                    'port_c_scope_39599: {
                        *CGlobals::CWF_Grouped_Atoms_EachNum.offset(i as isize) =
                            *tmp_flag.offset(i as isize);
                    }
                    i += 1;
                }
            }
            CGlobals::CWF_Grouped_Atoms = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_CWF_Grouped_Atoms as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_39435: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Num_CWF_Grouped_Atoms {
                    'port_c_scope_39556: {
                        let fresh1 = &raw mut *CGlobals::CWF_Grouped_Atoms.offset(i as isize);
                        *fresh1 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                                *CGlobals::CWF_Grouped_Atoms_EachNum.offset(i as isize) as size_t,
                            ),
                        ) as *mut ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_39436: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::atomnum {
                    'port_c_scope_39536: {
                        *tmp_flag.offset(i as isize) = 0 as ::core::ffi::c_int;
                    }
                    i += 1;
                }
            }
            'port_c_scope_39437: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_39489: {
                        k = *tmp_array.offset(i as isize) - 1 as ::core::ffi::c_int;
                        *(*CGlobals::CWF_Grouped_Atoms.offset(k as isize))
                            .offset(*tmp_flag.offset(k as isize) as isize) = i;
                        let fresh2 = &raw mut *tmp_flag.offset(k as isize);
                        *fresh2 += 1;
                    }
                    i += 1;
                }
            }
            free(tmp_array as *mut ::core::ffi::c_void);
            free(tmp_flag as *mut ::core::ffi::c_void);
            CGlobals::Num_CWF_MOs_Group = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_CWF_Grouped_Atoms as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_39441: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Num_CWF_Grouped_Atoms {
                    *CGlobals::Num_CWF_MOs_Group.offset(i as isize) = 0 as ::core::ffi::c_int;
                    i += 1;
                }
            }
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
    {
        'port_c_scope_39279: {
            let mut num: ::core::ffi::c_int = 0;
            let mut ar: [::core::ffi::c_int; 10] = [0; 10];
            let mut token: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut token2: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut copychar: [::core::ffi::c_char; 100] = [0; 100];
            let mut saveptr1: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            let mut saveptr2: *mut ::core::ffi::c_char =
                ::core::ptr::null_mut::<::core::ffi::c_char>();
            fp = input_find(b"<CWF.MO.Selection\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_39285: {
                    'port_c_scope_39286: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Num_CWF_Grouped_Atoms {
                            'port_c_scope_39313: {
                                fscanf(
                                    fp,
                                    b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    &raw mut num,
                                );
                                if i + 1 as ::core::ffi::c_int != j {
                                    'port_c_scope_39348: {
                                        if myid == Host_ID {
                                            'port_c_scope_39354: {
                                                printf(
                                                    b"Format error for CWF.MO.Selection: Group %d\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                    i + 1 as ::core::ffi::c_int,
                                                );
                                            }
                                        }
                                        po += 1;
                                    }
                                }
                                if num < 0 as ::core::ffi::c_int {
                                    'port_c_scope_39328: {
                                        if myid == Host_ID {
                                            'port_c_scope_39334: {
                                                printf(
                                                    b"The number of guiding functions should not be negative\n\0"
                                                        as *const u8 as *const ::core::ffi::c_char,
                                                );
                                            }
                                        }
                                        po += 1;
                                    }
                                }
                                *CGlobals::Num_CWF_MOs_Group.offset(i as isize) = num;
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"CWF.MO.Selection>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_39289: {
                            if myid == Host_ID {
                                'port_c_scope_39295: {
                                    printf(
                                        b"Format error for CWF.MO.Selection\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    input_logical(
        b"CWF.Wannier90.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::cwf2w90_output_flag,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"orderN.LNO.Occ.Cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LNO_Occ_Cutoff,
        1.0e-1f64,
    );
    input_double(
        b"orderN.LNO.Buffer\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orderN_LNO_Buffer,
        0.2f64,
    );
    CGlobals::LNOs_Num_predefined_flag = 0 as ::core::ffi::c_int;
    if CGlobals::LNO_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_39159: {
            fp = input_find(b"<LNOs.Num\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_39162: {
                    CGlobals::LNOs_Num_predefined_flag = 1 as ::core::ffi::c_int;
                    'port_c_scope_39164: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_39185: {
                                fscanf(
                                    fp,
                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                );
                                j = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut k,
                                );
                                *CGlobals::LNOs_Num_predefined.offset(j as isize) = k;
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"LNOs.Num>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                        'port_c_scope_39167: {
                            printf(
                                b"Format error for LNOs.Num\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    if CGlobals::LNOs_Num_predefined_flag == 0 as ::core::ffi::c_int
        && CGlobals::Solver == 12 as ::core::ffi::c_int
    {
        'port_c_scope_39128: {
            if myid == Host_ID {
                'port_c_scope_39140: {
                    printf(
                        b"For Cluster-LNO or Band-LNO, LNOs.Num should be specified.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::CWF_Kgrid1 = CGlobals::Kspace_grid1;
    CGlobals::CWF_Kgrid2 = CGlobals::Kspace_grid2;
    CGlobals::CWF_Kgrid3 = CGlobals::Kspace_grid3;
    input_logical(
        b"CWF.fileout.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CWF_fileout_flag,
        0 as ::core::ffi::c_int,
    );
    i_vec2[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec2[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec2[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    input_intv(
        b"CWF.Plot.SuperCells\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::CWF_Plot_SuperCells as *mut ::core::ffi::c_int,
        &raw mut i_vec2 as *mut ::core::ffi::c_int,
    );
    if CGlobals::Kspace_grid1
        < 2 as ::core::ffi::c_int * CGlobals::CWF_Plot_SuperCells[0 as ::core::ffi::c_int as usize]
            + 1 as ::core::ffi::c_int
        || CGlobals::Kspace_grid2
            < 2 as ::core::ffi::c_int
                * CGlobals::CWF_Plot_SuperCells[1 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
        || CGlobals::Kspace_grid3
            < 2 as ::core::ffi::c_int
                * CGlobals::CWF_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                + 1 as ::core::ffi::c_int
    {
        'port_c_scope_39011: {
            if myid == Host_ID {
                'port_c_scope_39023: {
                    printf(
                        b"Error for CWF: the following condition should be satisfied\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"      (2*CWF.Plot.SuperCells+1)<=Kspace_grid\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_int(
        b"CWF.fileout.Num\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CWF_fileout_Num,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Calc == 0 as ::core::ffi::c_int
    {
        'port_c_scope_38978: {
            printf(
                b"CWF.Calc should be switched on when CWF.fileout.flag=on.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int
        && (CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
            || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int)
    {
        'port_c_scope_38844: {
            CGlobals::CWF_file_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::CWF_fileout_Num as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<CWF.fileout.cube\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_38848: {
                    'port_c_scope_38849: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::CWF_fileout_Num {
                            'port_c_scope_38876: {
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::CWF_file_Atoms.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                                if *CGlobals::CWF_file_Atoms.offset(i as isize)
                                    < 1 as ::core::ffi::c_int
                                    || CGlobals::atomnum
                                        < *CGlobals::CWF_file_Atoms.offset(i as isize)
                                {
                                    'port_c_scope_38880: {
                                        printf(
                                            b"Format error for CWF.fileout.cube\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        MPI_Finalize();
                                        exit(0 as ::core::ffi::c_int);
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"CWF.fileout.cube>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_38852: {
                            printf(
                                b"Format error for CWF.fileout.cube\n\0" as *const u8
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
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_fileout_flag == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int
    {
        'port_c_scope_38707: {
            CGlobals::CWF_file_MOs = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::CWF_fileout_Num as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<CWF.fileout.cube\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_38711: {
                    'port_c_scope_38712: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::CWF_fileout_Num {
                            'port_c_scope_38739: {
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::CWF_file_MOs.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                                if *CGlobals::CWF_file_MOs.offset(i as isize)
                                    < 1 as ::core::ffi::c_int
                                    || CGlobals::Num_CWF_Grouped_Atoms
                                        < *CGlobals::CWF_file_MOs.offset(i as isize)
                                {
                                    'port_c_scope_38743: {
                                        printf(
                                            b"Format error for CWF.fileout.cube\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        MPI_Finalize();
                                        exit(0 as ::core::ffi::c_int);
                                    }
                                } else {
                                    'port_c_scope_38744: {
                                        let fresh3 =
                                            &raw mut *CGlobals::CWF_file_MOs.offset(i as isize);
                                        *fresh3 -= 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"CWF.fileout.cube>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_38715: {
                            printf(
                                b"Format error for CWF.fileout.cube\n\0" as *const u8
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
    input_logical(
        b"CWF.Energy.Decomposition\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CWF_Energy_Decomposition,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::CWF_Energy_Decomposition == 1 as ::core::ffi::c_int {
        CGlobals::Energy_Decomposition_flag = 1 as ::core::ffi::c_int;
    }
    if CGlobals::CWF_Energy_Decomposition == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Calc == 0 as ::core::ffi::c_int
    {
        'port_c_scope_38660: {
            if myid == Host_ID {
                'port_c_scope_38672: {
                    printf(
                        b"For CWF.Energy.Decomposition=on, CWF.Calc should be 'on'.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Energy_Decomposition == 1 as ::core::ffi::c_int
        && CGlobals::CWF_Guiding_Orbital != 2 as ::core::ffi::c_int
    {
        'port_c_scope_38623: {
            if myid == Host_ID {
                'port_c_scope_38635: {
                    printf(
                        b"For CWF.Energy.Decomposition=on, CWF.Guiding.Orbitals should be 'AO'.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::CWF_Calc == 1 as ::core::ffi::c_int {
        'port_c_scope_38271: {
            let mut spinsize: ::core::ffi::c_int = 0;
            let mut wan: ::core::ffi::c_int = 0;
            let mut spin: ::core::ffi::c_int = 0;
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                || CGlobals::SpinP_switch == 1 as ::core::ffi::c_int
            {
                'port_c_scope_38407: {
                    spinsize = 2 as ::core::ffi::c_int;
                    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_38517: {
                            CGlobals::TNum_CWFs = 0 as ::core::ffi::c_int;
                            'port_c_scope_38566: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= CGlobals::atomnum {
                                    'port_c_scope_38570: {
                                        wan = *CGlobals::WhatSpecies.offset(i as isize);
                                        CGlobals::TNum_CWFs +=
                                            *CGlobals::CWF_Num_predefined.offset(wan as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                        'port_c_scope_38520: {
                            let mut gidx: ::core::ffi::c_int = 0;
                            CGlobals::TNum_CWFs = 0 as ::core::ffi::c_int;
                            'port_c_scope_38536: {
                                gidx = 0 as ::core::ffi::c_int;
                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_38540: {
                                        CGlobals::TNum_CWFs +=
                                            *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                    }
                                    gidx += 1;
                                }
                            }
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 4 as ::core::ffi::c_int {
                        'port_c_scope_38523: {
                            CGlobals::TNum_CWFs = 30 as ::core::ffi::c_int * CGlobals::atomnum;
                        }
                    }
                }
            } else if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_38410: {
                    spinsize = 1 as ::core::ffi::c_int;
                    if CGlobals::CWF_Guiding_Orbital == 1 as ::core::ffi::c_int
                        || CGlobals::CWF_Guiding_Orbital == 2 as ::core::ffi::c_int
                    {
                        'port_c_scope_38414: {
                            CGlobals::TNum_CWFs = 0 as ::core::ffi::c_int;
                            'port_c_scope_38463: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= CGlobals::atomnum {
                                    'port_c_scope_38467: {
                                        wan = *CGlobals::WhatSpecies.offset(i as isize);
                                        CGlobals::TNum_CWFs += 2 as ::core::ffi::c_int
                                            * *CGlobals::CWF_Num_predefined.offset(wan as isize);
                                    }
                                    i += 1;
                                }
                            }
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 3 as ::core::ffi::c_int {
                        'port_c_scope_38417: {
                            let mut gidx: ::core::ffi::c_int = 0;
                            CGlobals::TNum_CWFs = 0 as ::core::ffi::c_int;
                            'port_c_scope_38433: {
                                gidx = 0 as ::core::ffi::c_int;
                                while gidx < CGlobals::Num_CWF_Grouped_Atoms {
                                    'port_c_scope_38437: {
                                        CGlobals::TNum_CWFs +=
                                            *CGlobals::Num_CWF_MOs_Group.offset(gidx as isize);
                                    }
                                    gidx += 1;
                                }
                            }
                        }
                    } else if CGlobals::CWF_Guiding_Orbital == 4 as ::core::ffi::c_int {
                        'port_c_scope_38420: {
                            CGlobals::TNum_CWFs = 30 as ::core::ffi::c_int * CGlobals::atomnum;
                        }
                    }
                }
            }
            CGlobals::CWF_Charge = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(spinsize as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_38275: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinsize {
                    'port_c_scope_38346: {
                        let fresh4 = &raw mut *CGlobals::CWF_Charge.offset(spin as isize);
                        *fresh4 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TNum_CWFs as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_38348: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TNum_CWFs {
                                *(*CGlobals::CWF_Charge.offset(spin as isize)).offset(i as isize) =
                                    0.0f64;
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
            CGlobals::CWF_Energy = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(spinsize as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_38277: {
                spin = 0 as ::core::ffi::c_int;
                while spin < spinsize {
                    'port_c_scope_38281: {
                        let fresh5 = &raw mut *CGlobals::CWF_Energy.offset(spin as isize);
                        *fresh5 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(CGlobals::TNum_CWFs as size_t),
                        ) as *mut ::core::ffi::c_double;
                        'port_c_scope_38283: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::TNum_CWFs {
                                *(*CGlobals::CWF_Energy.offset(spin as isize)).offset(i as isize) =
                                    0.0f64;
                                i += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    if CGlobals::Constraint_NCS_switch == 2 as ::core::ffi::c_int {
        'port_c_scope_38230: {
            'port_c_scope_38231: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_38235: {
                        *CGlobals::InitMagneticMoment.offset(i as isize) = fabs(
                            *CGlobals::InitN_USpin.offset(i as isize)
                                - *CGlobals::InitN_DSpin.offset(i as isize),
                        );
                    }
                    i += 1;
                }
            }
        }
    }
    input_logical(
        b"scf.core.hole\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::core_hole_state_flag,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"scf.base.penalty.value\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::base_core_hole_penalty_value,
        20.0f64,
    );
    fp = input_find(b"<core.hole.state\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_37931: {
            fgets(&raw mut buf as *mut ::core::ffi::c_char, MAXBUF, fp);
            sscanf(
                &raw mut buf as *mut ::core::ffi::c_char,
                b"%i %s %i\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Core_Hole_Atom,
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                &raw mut CGlobals::Core_Hole_J,
            );
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int
                && CGlobals::core_hole_state_flag == 1 as ::core::ffi::c_int
            {
                'port_c_scope_38145: {
                    if myid == Host_ID {
                        'port_c_scope_38157: {
                            printf(
                                b"The calculation with a core hole is not supported for non-spin polarized calculations.\n\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::Core_Hole_Atom < 1 as ::core::ffi::c_int
                || CGlobals::atomnum < CGlobals::Core_Hole_Atom
            {
                'port_c_scope_38113: {
                    if myid == Host_ID {
                        'port_c_scope_38125: {
                            printf(
                                b"The selected atom is invalid.\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"s\0" as *const u8 as *const ::core::ffi::c_char,
            ) != 0 as ::core::ffi::c_int
                && strcmp(
                    &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                    b"p\0" as *const u8 as *const ::core::ffi::c_char,
                ) != 0 as ::core::ffi::c_int
                && strcmp(
                    &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                    b"d\0" as *const u8 as *const ::core::ffi::c_char,
                ) != 0 as ::core::ffi::c_int
                && strcmp(
                    &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                    b"f\0" as *const u8 as *const ::core::ffi::c_char,
                ) != 0 as ::core::ffi::c_int
            {
                'port_c_scope_38048: {
                    if myid == Host_ID {
                        'port_c_scope_38060: {
                            printf(
                                b"The selected orbital is invalid.\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"s\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                l = 0 as ::core::ffi::c_int;
            }
            if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"p\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                l = 1 as ::core::ffi::c_int;
            }
            if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"d\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                l = 2 as ::core::ffi::c_int;
            }
            if strcmp(
                &raw mut CGlobals::Core_Hole_Orbital as *mut ::core::ffi::c_char,
                b"f\0" as *const u8 as *const ::core::ffi::c_char,
            ) == 0 as ::core::ffi::c_int
            {
                l = 3 as ::core::ffi::c_int;
            }
            if CGlobals::Core_Hole_J < 0 as ::core::ffi::c_int
                || 2 as ::core::ffi::c_int * (2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int)
                    < CGlobals::Core_Hole_J
            {
                'port_c_scope_37943: {
                    if myid == Host_ID {
                        'port_c_scope_37955: {
                            printf(
                                b"The orbital index should be within 0 to %i.\n\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                2 as ::core::ffi::c_int
                                    * (2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int),
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    let mut len1: ::core::ffi::c_double = 0.;
    let mut len2: ::core::ffi::c_double = 0.;
    let mut len3: ::core::ffi::c_double = 0.;
    len1 = sqrt(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    ));
    len2 = sqrt(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    ));
    len3 = sqrt(Dot_Product(
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
    ));
    CGlobals::Shortest_CellVec = len1;
    if len2 < CGlobals::Shortest_CellVec {
        CGlobals::Shortest_CellVec = len2;
    }
    if len3 < CGlobals::Shortest_CellVec {
        CGlobals::Shortest_CellVec = len3;
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_string2int(
        b"scf.coulomb.cutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::scf_coulomb_cutoff,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::Kerker_factor < 0.0f64
        && (CGlobals::Mixing_switch == 3 as ::core::ffi::c_int
            || CGlobals::Mixing_switch == 4 as ::core::ffi::c_int
            || CGlobals::Mixing_switch == 7 as ::core::ffi::c_int)
    {
        'port_c_scope_37196: {
            let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
            let mut CellV: ::core::ffi::c_double = 0.;
            let mut G0: ::core::ffi::c_double = 0.;
            let mut G12: ::core::ffi::c_double = 0.;
            let mut G22: ::core::ffi::c_double = 0.;
            let mut G32: ::core::ffi::c_double = 0.;
            let mut DG: ::core::ffi::c_double = 0.;
            let mut AG: ::core::ffi::c_double = 0.;
            Cross_Product(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut tmp as *mut ::core::ffi::c_double,
            );
            CellV = Dot_Product(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut tmp as *mut ::core::ffi::c_double,
            );
            CGlobals::Cell_Volume = fabs(CellV);
            Cross_Product(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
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
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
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
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut tmp as *mut ::core::ffi::c_double,
            );
            CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
                2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
            CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
                2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
            CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
                2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
            G12 = CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    * CGlobals::rtv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
            G22 = CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    * CGlobals::rtv[2 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
            G32 = CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                * CGlobals::rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                    * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                + CGlobals::rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                    * CGlobals::rtv[3 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize];
            G12 = sqrt(G12);
            G22 = sqrt(G22);
            G32 = sqrt(G32);
            if G12 < G22 {
                G0 = G12;
            } else {
                G0 = G22;
            }
            if G32 < G0 {
                G0 = G32;
            }
            AG = (G12 + G22 + G32) / 3.0f64;
            DG = (fabs(G22 - G12) + fabs(G32 - G22) + fabs(G12 - G32)) / 3.0f64;
            CGlobals::Kerker_factor = 0.5f64 / G0 * (2.0f64 * DG / AG + 1.0f64);
            if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_37227: {
                    printf(
                        b"Automatic determination of Kerker_factor:  %15.12f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        CGlobals::Kerker_factor,
                    );
                    fflush(CGlobals::stdout);
                }
            }
        }
    }
    input_logical(
        b"scf.dftD\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::dftD_switch,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"version.dftD\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::version_dftD,
        2 as ::core::ffi::c_int,
    );
    if CGlobals::version_dftD != 2 as ::core::ffi::c_int
        && CGlobals::version_dftD != 3 as ::core::ffi::c_int
    {
        'port_c_scope_37149: {
            if myid == Host_ID {
                'port_c_scope_37161: {
                    printf(
                        b"version.dftD should be 2 or 3.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::dftD_switch != 0 {
        'port_c_scope_36722: {
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            input_string2int(
                b"DFTD.Unit\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::unit_dftD,
                2 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
            input_double(
                b"DFTD.rcut_dftD\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::rcut_dftD,
                100.0f64,
            );
            input_double(
                b"DFTD.d\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::beta_dftD,
                20.0f64,
            );
            if CGlobals::unit_dftD == 0 as ::core::ffi::c_int {
                'port_c_scope_37077: {
                    CGlobals::rcut_dftD = CGlobals::rcut_dftD / BohrR;
                }
            }
            input_double(
                b"DFTD.scale6\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::scal6_dftD,
                0.75f64,
            );
            i_vec2[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            i_vec2[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            i_vec2[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            input_intv(
                b"DFTD.IntDirection\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
                &raw mut i_vec as *mut ::core::ffi::c_int,
                &raw mut i_vec2 as *mut ::core::ffi::c_int,
            );
            CGlobals::DFTD_IntDir1 = i_vec[0 as ::core::ffi::c_int as usize];
            CGlobals::DFTD_IntDir2 = i_vec[1 as ::core::ffi::c_int as usize];
            CGlobals::DFTD_IntDir3 = i_vec[2 as ::core::ffi::c_int as usize];
            'port_c_scope_36739: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_36995: {
                        *(*CGlobals::Gxyz.offset(i as isize))
                            .offset(60 as ::core::ffi::c_int as isize) = 1.0f64;
                    }
                    i += 1;
                }
            }
            fp = input_find(b"<DFTD.periodicity\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_36930: {
                    'port_c_scope_36931: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_36952: {
                                fscanf(
                                    fp,
                                    b"%d %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    (*CGlobals::Gxyz.offset(i as isize))
                                        .offset(60 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"DFTD.periodicity>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_36934: {
                            printf(
                                b"Format error for DFTD.periodicity\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"ZERO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"BJ\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            input_string2int(
                b"DFTD3.damp\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::DFTD3_damp_dftD,
                2 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
            if CGlobals::version_dftD == 3 as ::core::ffi::c_int {
                input_double(
                    b"DFTD.scale6\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::s6_dftD,
                    1.0f64,
                );
            }
            if CGlobals::XC_switch == 4 as ::core::ffi::c_int {
                'port_c_scope_36773: {
                    input_double(
                        b"DFTD.sr6\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::sr6_dftD,
                        1.217f64,
                    );
                    input_double(
                        b"DFTD.a1\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::a1_dftD,
                        0.4289f64,
                    );
                    input_double(
                        b"DFTD.a2\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::a2_dftD,
                        4.4407f64,
                    );
                    if CGlobals::DFTD3_damp_dftD == 1 as ::core::ffi::c_int {
                        input_double(
                            b"DFTD.scale8\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::s8_dftD,
                            0.722f64,
                        );
                    }
                    if CGlobals::DFTD3_damp_dftD == 2 as ::core::ffi::c_int {
                        input_double(
                            b"DFTD.scale8\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::s8_dftD,
                            0.7875f64,
                        );
                    }
                }
            } else {
                'port_c_scope_36774: {
                    input_double(
                        b"DFTD.scale8\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::s8_dftD,
                        0.5f64,
                    );
                    input_double(
                        b"DFTD.sr6\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::sr6_dftD,
                        1.0f64,
                    );
                    input_double(
                        b"DFTD.a1\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::a1_dftD,
                        0.5f64,
                    );
                    input_double(
                        b"DFTD.a2\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::a2_dftD,
                        5.0f64,
                    );
                }
            }
            input_double(
                b"DFTD.cncut_dftD\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::cncut_dftD,
                40.0f64,
            );
            if CGlobals::unit_dftD == 0 as ::core::ffi::c_int {
                'port_c_scope_36751: {
                    CGlobals::cncut_dftD = CGlobals::cncut_dftD / BohrR;
                }
            }
        }
    }
    'port_c_scope_11225: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_36689: {
                'port_c_scope_36690: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_36694: {
                            CGlobals::Cell_Fixed_XYZ[i as usize][j as usize] =
                                0 as ::core::ffi::c_int;
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    if CGlobals::MD_switch == 18 as ::core::ffi::c_int
        && CGlobals::cellopt_switch == 5 as ::core::ffi::c_int
    {
        'port_c_scope_36641: {
            'port_c_scope_36642: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_36646: {
                        'port_c_scope_36647: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_36651: {
                                    CGlobals::Cell_Fixed_XYZ[i as usize][j as usize] =
                                        0 as ::core::ffi::c_int;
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
    if CGlobals::MD_switch == 18 as ::core::ffi::c_int
        && CGlobals::cellopt_switch == 6 as ::core::ffi::c_int
    {
        'port_c_scope_36238: {
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 18 as ::core::ffi::c_int
        && CGlobals::cellopt_switch == 7 as ::core::ffi::c_int
    {
        'port_c_scope_36241: {
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 17 as ::core::ffi::c_int
        && CGlobals::cellopt_switch == 6 as ::core::ffi::c_int
    {
        'port_c_scope_36244: {
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::MD_switch == 17 as ::core::ffi::c_int
        && CGlobals::cellopt_switch == 7 as ::core::ffi::c_int
    {
        'port_c_scope_36247: {
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[1 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[2 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::Cell_Fixed_XYZ[3 as ::core::ffi::c_int as usize]
                [3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    }
    fp = input_find(b"<MD.Fixed.Cell.Vectors\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_36160: {
            'port_c_scope_36161: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_36182: {
                        fscanf(
                            fp,
                            b"%d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                            (&raw mut *(&raw mut CGlobals::Cell_Fixed_XYZ
                                as *mut [::core::ffi::c_int; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_int)
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                            (&raw mut *(&raw mut CGlobals::Cell_Fixed_XYZ
                                as *mut [::core::ffi::c_int; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_int)
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                            (&raw mut *(&raw mut CGlobals::Cell_Fixed_XYZ
                                as *mut [::core::ffi::c_int; 4])
                                .offset(i as isize)
                                as *mut ::core::ffi::c_int)
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(b"MD.Fixed.Cell.Vectors>\0" as *const u8 as *const ::core::ffi::c_char)
                == 0
            {
                'port_c_scope_36164: {
                    printf(
                        b"Format error for MD.Fixed.Cell.Vectors\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    fp = input_find(b"<MD.Fixed.XYZ\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_36065: {
            'port_c_scope_36066: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_36101: {
                        fscanf(
                            fp,
                            b"%d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            (*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                            (*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                            (*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_int,
                        );
                    }
                    i += 1;
                }
            }
            if input_last(b"MD.Fixed.XYZ>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_36069: {
                    if myid == Host_ID {
                        printf(
                            b"Format error for MD.Fixed.XYZ\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                    }
                    po += 1;
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    CGlobals::MD_Init_Velocity = 0 as ::core::ffi::c_int;
    fp = input_find(b"<MD.Init.Velocity\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_35868: {
            CGlobals::MD_Init_Velocity = 1 as ::core::ffi::c_int;
            'port_c_scope_35870: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_35891: {
                        fscanf(
                            fp,
                            b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            (*CGlobals::Gxyz.offset(i as isize))
                                .offset(24 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(i as isize))
                                .offset(25 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(i as isize))
                                .offset(26 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                        'port_c_scope_35893: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_35897: {
                                    if *(*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                                        .offset(j as isize)
                                        == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_35900: {
                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset((23 as ::core::ffi::c_int + j) as isize) =
                                                *(*CGlobals::Gxyz.offset(i as isize)).offset(
                                                    (23 as ::core::ffi::c_int + j) as isize,
                                                ) * 0.4571028f64
                                                    * 0.000001f64;
                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset((26 as ::core::ffi::c_int + j) as isize) =
                                                *(*CGlobals::Gxyz.offset(i as isize)).offset(
                                                    (23 as ::core::ffi::c_int + j) as isize,
                                                );
                                        }
                                    } else {
                                        'port_c_scope_35901: {
                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset((23 as ::core::ffi::c_int + j) as isize) =
                                                0.0f64;
                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset((26 as ::core::ffi::c_int + j) as isize) =
                                                0.0f64;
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
            if input_last(b"MD.Init.Velocity>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_35873: {
                    printf(
                        b"Format error for MD.Init.Velocity\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    fp = input_find(b"<MD.Init.Velocity.Prev\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_35713: {
            CGlobals::MD_Init_Velocity = 1 as ::core::ffi::c_int;
            'port_c_scope_35715: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_35736: {
                        fscanf(
                            fp,
                            b"%d %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            (*CGlobals::Gxyz.offset(i as isize))
                                .offset(27 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(i as isize))
                                .offset(28 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::Gxyz.offset(i as isize))
                                .offset(29 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                        'port_c_scope_35738: {
                            j = 1 as ::core::ffi::c_int;
                            while j <= 3 as ::core::ffi::c_int {
                                'port_c_scope_35742: {
                                    if *(*CGlobals::atom_Fixed_XYZ.offset(i as isize))
                                        .offset(j as isize)
                                        == 0 as ::core::ffi::c_int
                                    {
                                        'port_c_scope_35745: {
                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset((26 as ::core::ffi::c_int + j) as isize) =
                                                *(*CGlobals::Gxyz.offset(i as isize)).offset(
                                                    (26 as ::core::ffi::c_int + j) as isize,
                                                ) * 0.4571028f64
                                                    * 0.000001f64;
                                        }
                                    } else {
                                        'port_c_scope_35746: {
                                            *(*CGlobals::Gxyz.offset(i as isize))
                                                .offset((26 as ::core::ffi::c_int + j) as isize) =
                                                0.0f64;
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
            if input_last(b"MD.Init.Velocity.Prev>\0" as *const u8 as *const ::core::ffi::c_char)
                == 0
            {
                'port_c_scope_35718: {
                    printf(
                        b"Format error for MD.Init.Velocity.Prev\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
        }
    }
    input_double(
        b"NH.R\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::NH_R,
        0.0f64,
    );
    input_double(
        b"NH.nzeta\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::NH_nzeta,
        0.0f64,
    );
    input_double(
        b"NH.czeta\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::NH_czeta,
        0.0f64,
    );
    if CGlobals::MD_switch == 14 as ::core::ffi::c_int {
        'port_c_scope_35412: {
            input_int(
                b"MD.num.AtomGroup\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::num_AtGr,
                1 as ::core::ffi::c_int,
            );
            Allocate_Arrays(10 as ::core::ffi::c_int);
            let mut chk_vs4: ::core::ffi::c_int = 0;
            'port_c_scope_35416: {
                k = 1 as ::core::ffi::c_int;
                while k <= CGlobals::num_AtGr {
                    'port_c_scope_35653: {
                        *CGlobals::atnum_AtGr.offset(k as isize) = 0 as ::core::ffi::c_int;
                    }
                    k += 1;
                }
            }
            fp = input_find(b"<MD.AtomGroup\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_35419: {
                    'port_c_scope_35420: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::atomnum {
                            'port_c_scope_35557: {
                                fscanf(
                                    fp,
                                    b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    CGlobals::AtomGr.offset(i as isize) as *mut ::core::ffi::c_int,
                                );
                                chk_vs4 = 0 as ::core::ffi::c_int;
                                'port_c_scope_35560: {
                                    k = 1 as ::core::ffi::c_int;
                                    while k <= CGlobals::num_AtGr {
                                        'port_c_scope_35580: {
                                            if *CGlobals::AtomGr.offset(i as isize) == k {
                                                'port_c_scope_35583: {
                                                    *CGlobals::atnum_AtGr.offset(k as isize) +=
                                                        1 as ::core::ffi::c_int;
                                                    chk_vs4 = 1 as ::core::ffi::c_int;
                                                }
                                            }
                                        }
                                        k += 1;
                                    }
                                }
                                if chk_vs4 == 0 as ::core::ffi::c_int {
                                    'port_c_scope_35563: {
                                        printf(
                                            b"Please check your input for atom group!!\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        po += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"MD.AtomGroup>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_35539: {
                            printf(
                                b"Format error for MD.AtomGroup\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                        'port_c_scope_35424: {
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                            printf(
                                b"*************************************************************** \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"  Multi heat-bath MD calculation with velocity scaling method   \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"                                                                \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"  Number of atom groups = %d \n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                CGlobals::num_AtGr,
                            );
                            'port_c_scope_35430: {
                                k = 1 as ::core::ffi::c_int;
                                while k <= CGlobals::num_AtGr {
                                    'port_c_scope_35480: {
                                        printf(
                                            b"  Number of atoms in group  %d  =  %d \n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            k,
                                            *CGlobals::atnum_AtGr.offset(k as isize),
                                        );
                                    }
                                    k += 1;
                                }
                            }
                            'port_c_scope_35431: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= CGlobals::atomnum {
                                    'port_c_scope_35454: {
                                        printf(
                                            b"  Atom  %d  : group  %d  \n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            i,
                                            *CGlobals::AtomGr.offset(i as isize),
                                        );
                                    }
                                    i += 1;
                                }
                            }
                            printf(
                                b"                                                                \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"*************************************************************** \n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                        }
                    }
                }
            }
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_35133: {
            fp = input_find(b"<Hubbard.U.values\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_35218: {
                    'port_c_scope_35219: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_35333: {
                                'port_c_scope_35334: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                                        'port_c_scope_35338: {
                                            'port_c_scope_35339: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                                        .offset(l as isize)
                                                {
                                                    'port_c_scope_35343: {
                                                        *(*(*CGlobals::Hub_U_Basis
                                                            .offset(i as isize))
                                                        .offset(l as isize))
                                                        .offset(mul as isize) = 0.0f64;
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
                    'port_c_scope_35220: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_35241: {
                                fscanf(
                                    fp,
                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                );
                                j = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                'port_c_scope_35244: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= *CGlobals::Spe_MaxL_Basis.offset(j as isize) {
                                        'port_c_scope_35248: {
                                            'port_c_scope_35249: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_Basis.offset(j as isize))
                                                        .offset(l as isize)
                                                {
                                                    'port_c_scope_35253: {
                                                        fscanf(
                                                            fp,
                                                            b"%s %lf\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            (*(*CGlobals::Hub_U_Basis
                                                                .offset(j as isize))
                                                            .offset(l as isize))
                                                            .offset(mul as isize)
                                                                as *mut ::core::ffi::c_double,
                                                        );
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
                    if input_last(b"Hubbard.U.values>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_35223: {
                            printf(
                                b"Format error for Hubbard.U.values\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            'port_c_scope_35135: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_35139: {
                        'port_c_scope_35140: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                                'port_c_scope_35144: {
                                    'port_c_scope_35145: {
                                        mul = 0 as ::core::ffi::c_int;
                                        while mul
                                            < *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                                .offset(l as isize)
                                        {
                                            'port_c_scope_35149: {
                                                *(*(*CGlobals::Hub_U_Basis.offset(i as isize))
                                                    .offset(l as isize))
                                                .offset(mul as isize) = *(*(*CGlobals::Hub_U_Basis
                                                    .offset(i as isize))
                                                .offset(l as isize))
                                                .offset(mul as isize)
                                                    / eV2Hartree;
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
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
        && CGlobals::Yukawa_on != 1 as ::core::ffi::c_int
    {
        'port_c_scope_34841: {
            fp = input_find(b"<Hund.J.values\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_34927: {
                    'port_c_scope_34928: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_35044: {
                                'port_c_scope_35045: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                                        'port_c_scope_35049: {
                                            'port_c_scope_35050: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                                        .offset(l as isize)
                                                {
                                                    'port_c_scope_35054: {
                                                        *(*(*CGlobals::Hund_J_Basis
                                                            .offset(i as isize))
                                                        .offset(l as isize))
                                                        .offset(mul as isize) = 0.0f64;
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
                    'port_c_scope_34929: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::SpeciesNum {
                            'port_c_scope_34950: {
                                fscanf(
                                    fp,
                                    b"%s\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut Species as *mut ::core::ffi::c_char,
                                );
                                j = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
                                'port_c_scope_34953: {
                                    l = 0 as ::core::ffi::c_int;
                                    while l <= *CGlobals::Spe_MaxL_Basis.offset(j as isize) {
                                        'port_c_scope_34957: {
                                            'port_c_scope_34958: {
                                                mul = 0 as ::core::ffi::c_int;
                                                while mul
                                                    < *(*CGlobals::Spe_Num_Basis.offset(j as isize))
                                                        .offset(l as isize)
                                                {
                                                    'port_c_scope_34962: {
                                                        fscanf(
                                                            fp,
                                                            b"%s %lf\0" as *const u8
                                                                as *const ::core::ffi::c_char,
                                                            &raw mut buf
                                                                as *mut ::core::ffi::c_char,
                                                            (*(*CGlobals::Hund_J_Basis
                                                                .offset(j as isize))
                                                            .offset(l as isize))
                                                            .offset(mul as isize)
                                                                as *mut ::core::ffi::c_double,
                                                        );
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
                    if input_last(b"Hund.J.values>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_34932: {
                            printf(
                                b"Format error for Hund.J.values\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            'port_c_scope_34843: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_34847: {
                        'port_c_scope_34848: {
                            l = 0 as ::core::ffi::c_int;
                            while l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                                'port_c_scope_34852: {
                                    'port_c_scope_34853: {
                                        mul = 0 as ::core::ffi::c_int;
                                        while mul
                                            < *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                                .offset(l as isize)
                                        {
                                            'port_c_scope_34857: {
                                                *(*(*CGlobals::Hund_J_Basis.offset(i as isize))
                                                    .offset(l as isize))
                                                .offset(mul as isize) =
                                                    *(*(*CGlobals::Hund_J_Basis
                                                        .offset(i as isize))
                                                    .offset(l as isize))
                                                    .offset(mul as isize)
                                                        / eV2Hartree;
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
        }
    }
    if CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_Type == 2 as ::core::ffi::c_int
    {
        'port_c_scope_34502: {
            CGlobals::Nmul = 0 as ::core::ffi::c_int;
            'port_c_scope_34504: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::SpeciesNum {
                    'port_c_scope_34696: {
                        'port_c_scope_34697: {
                            dum_l = 0 as ::core::ffi::c_int;
                            while dum_l <= *CGlobals::Spe_MaxL_Basis.offset(i as isize) {
                                'port_c_scope_34701: {
                                    'port_c_scope_34702: {
                                        dum_mul = 0 as ::core::ffi::c_int;
                                        while dum_mul
                                            < *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                                .offset(dum_l as isize)
                                        {
                                            'port_c_scope_34706: {
                                                Uval = *(*(*CGlobals::Hub_U_Basis
                                                    .offset(i as isize))
                                                .offset(dum_l as isize))
                                                .offset(dum_mul as isize);
                                                Jval = *(*(*CGlobals::Hund_J_Basis
                                                    .offset(i as isize))
                                                .offset(dum_l as isize))
                                                .offset(dum_mul as isize);
                                                if Uval > 1.0e-5f64 || Jval > 1.0e-5f64 {
                                                    'port_c_scope_34711: {
                                                        CGlobals::Nmul += 1;
                                                        *(*(*CGlobals::Nonzero_UJ
                                                            .offset(i as isize))
                                                        .offset(dum_l as isize))
                                                        .offset(dum_mul as isize) = CGlobals::Nmul;
                                                    }
                                                } else {
                                                    'port_c_scope_34712: {
                                                        *(*(*CGlobals::Nonzero_UJ
                                                            .offset(i as isize))
                                                        .offset(dum_l as isize))
                                                        .offset(dum_mul as isize) =
                                                            0 as ::core::ffi::c_int;
                                                    }
                                                }
                                            }
                                            dum_mul += 1;
                                        }
                                    }
                                }
                                dum_l += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            CGlobals::Coulomb_Array = malloc(
                (::core::mem::size_of::<*mut *mut *mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Nmul + 1 as ::core::ffi::c_int) as size_t),
            )
                as *mut *mut *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_34506: {
                i = 0 as ::core::ffi::c_int;
                while i <= CGlobals::Nmul {
                    'port_c_scope_34510: {
                        let fresh6 = &raw mut *CGlobals::Coulomb_Array.offset(i as isize);
                        *fresh6 = malloc(
                            (::core::mem::size_of::<*mut *mut *mut ::core::ffi::c_double>()
                                as size_t)
                                .wrapping_mul(7 as size_t),
                        )
                            as *mut *mut *mut *mut ::core::ffi::c_double;
                        'port_c_scope_34512: {
                            a = 0 as ::core::ffi::c_int;
                            while a < 7 as ::core::ffi::c_int {
                                'port_c_scope_34516: {
                                    let fresh7 = &raw mut *(*CGlobals::Coulomb_Array
                                        .offset(i as isize))
                                    .offset(a as isize);
                                    *fresh7 = malloc(
                                        (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>()
                                            as size_t)
                                            .wrapping_mul(7 as size_t),
                                    )
                                        as *mut *mut *mut ::core::ffi::c_double;
                                    'port_c_scope_34518: {
                                        b = 0 as ::core::ffi::c_int;
                                        while b < 7 as ::core::ffi::c_int {
                                            'port_c_scope_34522: {
                                                let fresh8 =
                                                    &raw mut *(*(*CGlobals::Coulomb_Array
                                                        .offset(i as isize))
                                                    .offset(a as isize))
                                                    .offset(b as isize);
                                                *fresh8 = malloc(
                                                    (::core::mem::size_of::<
                                                        *mut ::core::ffi::c_double,
                                                    >(
                                                    )
                                                        as size_t)
                                                        .wrapping_mul(7 as size_t),
                                                )
                                                    as *mut *mut ::core::ffi::c_double;
                                                'port_c_scope_34524: {
                                                    c = 0 as ::core::ffi::c_int;
                                                    while c < 7 as ::core::ffi::c_int {
                                                        'port_c_scope_34528: {
                                                            let fresh9 =
                                                                &raw mut *(*(*(*CGlobals::Coulomb_Array
                                                                    .offset(i as isize))
                                                                .offset(a as isize))
                                                                .offset(b as isize))
                                                                .offset(c as isize);
                                                            *fresh9 = malloc(
                                                                (::core::mem::size_of::<
                                                                    ::core::ffi::c_double,
                                                                >(
                                                                )
                                                                    as size_t)
                                                                    .wrapping_mul(7 as size_t),
                                                            )
                                                                as *mut ::core::ffi::c_double;
                                                            'port_c_scope_34530: {
                                                                d = 0 as ::core::ffi::c_int;
                                                                while d < 7 as ::core::ffi::c_int {
                                                                    'port_c_scope_34534: {
                                                                        *(*(*(*(*CGlobals::Coulomb_Array.offset(i as isize))
                                                                            .offset(a as isize))
                                                                            .offset(b as isize))
                                                                            .offset(c as isize))
                                                                            .offset(d as isize) = 0.0f64;
                                                                    }
                                                                    d += 1;
                                                                }
                                                            }
                                                        }
                                                        c += 1;
                                                    }
                                                }
                                            }
                                            b += 1;
                                        }
                                    }
                                }
                                a += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
    }
    input_int(
        b"scf.maxIter\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFTSCF_loop,
        40 as ::core::ffi::c_int,
    );
    if CGlobals::DFTSCF_loop < 0 as ::core::ffi::c_int {
        'port_c_scope_34480: {
            printf(b"scf.maxIter should be over 0.\n\0" as *const u8 as *const ::core::ffi::c_char);
            po += 1;
        }
    }
    input_int(
        b"scf.Npoles.ON2\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ON2_Npoles,
        100 as ::core::ffi::c_int,
    );
    if CGlobals::ON2_Npoles < 0 as ::core::ffi::c_int {
        'port_c_scope_34458: {
            printf(
                b"scf.Npoles.ON2 should be over 0.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            po += 1;
        }
    }
    input_int(
        b"scf.Npoles.EGAC\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::EGAC_Npoles,
        80 as ::core::ffi::c_int,
    );
    if CGlobals::EGAC_Npoles < 0 as ::core::ffi::c_int {
        'port_c_scope_34436: {
            printf(
                b"scf.Npoles.EGAC should be over 0.\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
            po += 1;
        }
    }
    CGlobals::EGAC_Npoles_CF = CGlobals::EGAC_Npoles;
    input_int(
        b"scf.DIIS.History.EGAC\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DIIS_History_EGAC,
        2 as ::core::ffi::c_int,
    );
    input_logical(
        b"scf.AC.flag.EGAC\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::AC_flag_EGAC,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"scf.GF.EGAC\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::scf_GF_EGAC,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"Atoms.NetCharge\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Given_Total_Charge,
        0.0f64,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"alloff\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[1 as ::core::ffi::c_int as usize] = -(1 as ::core::ffi::c_int);
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"on\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"c2n\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[3 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"pp\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[4 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"scf.restart\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Scf_RestartFromFile,
        5 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    ret = input_string(
        b"scf.restart.filename\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
    );
    CGlobals::scf_coulomb_cutoff_CoreHole = 0 as ::core::ffi::c_int;
    if CGlobals::scf_coulomb_cutoff == 1 as ::core::ffi::c_int
        && CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int
        && ret == 1 as ::core::ffi::c_int
    {
        'port_c_scope_34281: {
            CGlobals::scf_coulomb_cutoff_CoreHole = 1 as ::core::ffi::c_int;
        }
    }
    if CGlobals::Scf_RestartFromFile == -(1 as ::core::ffi::c_int) {
        'port_c_scope_34219: {
            CGlobals::Scf_RestartToFile = 0 as ::core::ffi::c_int;
        }
    } else if CGlobals::Scf_RestartFromFile == 0 as ::core::ffi::c_int {
        'port_c_scope_34222: {
            CGlobals::Scf_RestartToFile = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int {
        'port_c_scope_34225: {
            CGlobals::Scf_RestartToFile = 1 as ::core::ffi::c_int;
        }
    } else if CGlobals::Scf_RestartFromFile == 2 as ::core::ffi::c_int {
        'port_c_scope_34228: {
            CGlobals::Scf_RestartToFile = 0 as ::core::ffi::c_int;
        }
    } else if CGlobals::Scf_RestartFromFile == 3 as ::core::ffi::c_int {
        'port_c_scope_34231: {
            CGlobals::Scf_RestartFromFile = 1 as ::core::ffi::c_int;
            CGlobals::Scf_RestartToFile = 0 as ::core::ffi::c_int;
            CGlobals::MD_switch = 0 as ::core::ffi::c_int;
            CGlobals::DFTSCF_loop = 1 as ::core::ffi::c_int;
        }
    }
    CGlobals::Use_of_Collinear_Restart = 0 as ::core::ffi::c_int;
    if CGlobals::Scf_RestartFromFile == 2 as ::core::ffi::c_int {
        'port_c_scope_34203: {
            CGlobals::Scf_RestartFromFile = 1 as ::core::ffi::c_int;
            CGlobals::Use_of_Collinear_Restart = 1 as ::core::ffi::c_int;
        }
    }
    input_double(
        b"scf.Restart.Spin.Angle.Theta\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Restart_Spin_Angle_Theta,
        0.0f64,
    );
    input_double(
        b"scf.Restart.Spin.Angle.Phi\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Restart_Spin_Angle_Phi,
        0.0f64,
    );
    if CGlobals::Use_of_Collinear_Restart == 1 as ::core::ffi::c_int
        && CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int
    {
        'port_c_scope_34029: {
            sprintf(
                &raw mut file_check as *mut ::core::ffi::c_char,
                b"%s%s_rst/%s.crst_check\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut file_check as *mut ::core::ffi::c_char,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_34033: {
                    fscanf(
                        fp,
                        b"%d %d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                    );
                    fclose(fp);
                    CGlobals::SpinP_switch_RestartFiles = i_vec[4 as ::core::ffi::c_int as usize];
                    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int {
                        'port_c_scope_34079: {
                            if myid == Host_ID {
                                'port_c_scope_34091: {
                                    printf(
                                        b"scf.restart=c2n is supported only for non-collinear calculations.\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                    if i_vec[4 as ::core::ffi::c_int as usize] == 3 as ::core::ffi::c_int {
                        'port_c_scope_34049: {
                            if myid == Host_ID {
                                'port_c_scope_34061: {
                                    printf(
                                        b"Restart files should be obtained from a collinear calculation in case of scf.restart=c2n.\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_34034: {
                    printf(
                        b"Failure of reading %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_check as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    if CGlobals::Scf_RestartFromFile == 1 as ::core::ffi::c_int {
        'port_c_scope_32727: {
            MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs1);
            sprintf(
                &raw mut file_check as *mut ::core::ffi::c_char,
                b"%s%s_rst/%s.crst_check\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
            );
            fp = fopen(
                &raw mut file_check as *mut ::core::ffi::c_char,
                b"r\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp.is_null() {
                'port_c_scope_32732: {
                    fscanf(
                        fp,
                        b"%d %d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(3 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                        (&raw mut i_vec as *mut ::core::ffi::c_int)
                            .offset(4 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_int,
                    );
                    fclose(fp);
                    MPI_Barrier(CGlobals::mpi_comm_level1);
                    if i_vec[0 as ::core::ffi::c_int as usize] != numprocs1 {
                        'port_c_scope_32747: {
                            Remake_RestartFile(
                                numprocs1,
                                i_vec[0 as ::core::ffi::c_int as usize],
                                i_vec[1 as ::core::ffi::c_int as usize],
                                i_vec[2 as ::core::ffi::c_int as usize],
                                i_vec[3 as ::core::ffi::c_int as usize],
                                i_vec[4 as ::core::ffi::c_int as usize],
                            );
                        }
                    }
                }
            } else {
                'port_c_scope_32733: {
                    printf(
                        b"Failure of reading %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut file_check as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    input_logical(
        b"scf.Generalized.Bloch\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::GB_switch,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::SpinP_switch != 3 as ::core::ffi::c_int
        && CGlobals::GB_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_32682: {
            if myid == Host_ID {
                'port_c_scope_32694: {
                    printf(
                        b"Generalized Bloch theorem is not supported for the collinear DFT calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::GB_switch == 1 as ::core::ffi::c_int
        && CGlobals::SO_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_32586: {
            if myid == Host_ID {
                'port_c_scope_32657: {
                    printf(
                        b"Spin-orbit coupling is not supported for the generalized Bloch theorem.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"Check your input file.\n\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    } else {
        'port_c_scope_32587: {
            r_vec[0 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
            r_vec[2 as ::core::ffi::c_int as usize] = 0.0f64;
            input_doublev(
                b"Spin.Spiral.Vector\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
                &raw mut r_vec2 as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            CGlobals::q1_GB = r_vec2[0 as ::core::ffi::c_int as usize];
            CGlobals::q2_GB = r_vec2[1 as ::core::ffi::c_int as usize];
            CGlobals::q3_GB = r_vec2[2 as ::core::ffi::c_int as usize];
        }
    }
    input_logical(
        b"Band.dispersion\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Band_disp_switch,
        0 as ::core::ffi::c_int,
    );
    CGlobals::Band_kpath = ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
    CGlobals::Band_kname = ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_char>();
    CGlobals::Band_N_perpath = ::core::ptr::null_mut::<::core::ffi::c_int>();
    input_int(
        b"Band.Nkpath\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Band_Nkpath,
        0 as ::core::ffi::c_int,
    );
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
        printf(
            b"Band.Nkpath=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
            CGlobals::Band_Nkpath,
        );
    }
    if CGlobals::Band_Nkpath > 0 as ::core::ffi::c_int {
        'port_c_scope_30828: {
            CGlobals::Band_kPathUnit = 0 as ::core::ffi::c_int;
            fp = input_find(b"<Band.kpath.UnitCell\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_32306: {
                    CGlobals::Band_kPathUnit = 1 as ::core::ffi::c_int;
                    'port_c_scope_32352: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_32475: {
                                fscanf(
                                    fp,
                                    b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut CGlobals::Band_UnitCell
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::Band_UnitCell
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::Band_UnitCell
                                        as *mut [::core::ffi::c_double; 4])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"Band.kpath.UnitCell>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_32457: {
                            printf(
                                b"Format error near Band.kpath.UnitCell>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                    if myid == Host_ID {
                        'port_c_scope_32407: {
                            'port_c_scope_32408: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_32412: {
                                        printf(
                                            b"%lf %lf %lf\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::Band_UnitCell[i as usize]
                                                [1 as ::core::ffi::c_int as usize],
                                            CGlobals::Band_UnitCell[i as usize]
                                                [2 as ::core::ffi::c_int as usize],
                                            CGlobals::Band_UnitCell[i as usize]
                                                [3 as ::core::ffi::c_int as usize],
                                        );
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                    if CGlobals::unitvector_unit == 0 as ::core::ffi::c_int {
                        'port_c_scope_32357: {
                            'port_c_scope_32358: {
                                i = 1 as ::core::ffi::c_int;
                                while i <= 3 as ::core::ffi::c_int {
                                    'port_c_scope_32362: {
                                        j = 1 as ::core::ffi::c_int;
                                        while j <= 3 as ::core::ffi::c_int {
                                            CGlobals::Band_UnitCell[i as usize][j as usize] =
                                                CGlobals::Band_UnitCell[i as usize][j as usize]
                                                    / BohrR;
                                            j += 1;
                                        }
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                }
            } else {
                'port_c_scope_32307: {
                    'port_c_scope_32308: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_32312: {
                                j = 1 as ::core::ffi::c_int;
                                while j <= 3 as ::core::ffi::c_int {
                                    CGlobals::Band_UnitCell[i as usize][j as usize] =
                                        CGlobals::tv[i as usize][j as usize];
                                    j += 1;
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            CGlobals::Band_N_perpath = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut ::core::ffi::c_int;
            'port_c_scope_30832: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    *CGlobals::Band_N_perpath.offset(i as isize) = 0 as ::core::ffi::c_int;
                    i += 1;
                }
            }
            CGlobals::Band_kpath = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_30834: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_32170: {
                        let fresh10 = &raw mut *CGlobals::Band_kpath.offset(i as isize);
                        *fresh10 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_32172: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_32176: {
                                    let fresh11 = &raw mut *(*CGlobals::Band_kpath
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh11 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(4 as size_t),
                                    )
                                        as *mut ::core::ffi::c_double;
                                    'port_c_scope_32178: {
                                        k = 0 as ::core::ffi::c_int;
                                        while k < 4 as ::core::ffi::c_int {
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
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
            CGlobals::Band_kname = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut *mut ::core::ffi::c_char;
            'port_c_scope_30836: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Band_Nkpath + 1 as ::core::ffi::c_int {
                    'port_c_scope_32095: {
                        let fresh12 = &raw mut *CGlobals::Band_kname.offset(i as isize);
                        *fresh12 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                                .wrapping_mul(3 as size_t),
                        ) as *mut *mut ::core::ffi::c_char;
                        'port_c_scope_32097: {
                            j = 0 as ::core::ffi::c_int;
                            while j < 3 as ::core::ffi::c_int {
                                'port_c_scope_32101: {
                                    let fresh13 = &raw mut *(*CGlobals::Band_kname
                                        .offset(i as isize))
                                    .offset(j as isize);
                                    *fresh13 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                            .wrapping_mul(YOUSO10 as size_t),
                                    )
                                        as *mut ::core::ffi::c_char;
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            if myid == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                printf(b"kpath\n\0" as *const u8 as *const ::core::ffi::c_char);
            }
            fp = input_find(b"<Band.kpath\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_31807: {
                    'port_c_scope_31818: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= CGlobals::Band_Nkpath {
                            'port_c_scope_31839: {
                                fscanf(
                                    fp,
                                    b"%d %lf %lf %lf %lf %lf %lf %s %s\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    CGlobals::Band_N_perpath.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*(*CGlobals::Band_kpath.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize))
                                    .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::Band_kname.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                );
                                if myid == Host_ID
                                    && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                                {
                                    'port_c_scope_31843: {
                                        printf(
                                            b"%d (%lf %lf %lf) (%lf %lf %lf) %s %s\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            *CGlobals::Band_N_perpath.offset(i as isize),
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                            .offset(3 as ::core::ffi::c_int as isize),
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                            *(*(*CGlobals::Band_kpath.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                            .offset(3 as ::core::ffi::c_int as isize),
                                            *(*CGlobals::Band_kname.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            *(*CGlobals::Band_kname.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Band.kpath>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_31821: {
                            printf(
                                b"Format error near Band.kpath>\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            } else {
                'port_c_scope_31808: {
                    printf(
                        b"<Band.kpath is necessary.\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            if CGlobals::Band_kPathUnit != 0 {
                'port_c_scope_30841: {
                    kpath_changeunit(
                        &raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4],
                        &raw mut CGlobals::Band_UnitCell as *mut [::core::ffi::c_double; 4],
                        CGlobals::Band_Nkpath,
                        CGlobals::Band_kpath,
                    );
                }
            }
        }
    }
    input_int(
        b"1DFFT.NumGridK\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Ngrid_NormK,
        900 as ::core::ffi::c_int,
    );
    if CGlobals::Ngrid_NormK < GL_Mesh {
        CGlobals::List_YOUSO[15 as ::core::ffi::c_int as usize] =
            GL_Mesh + 10 as ::core::ffi::c_int;
    } else {
        CGlobals::List_YOUSO[15 as ::core::ffi::c_int as usize] =
            CGlobals::Ngrid_NormK + 2 as ::core::ffi::c_int;
    }
    input_double(
        b"1DFFT.EnergyCutoff\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut ecutoff1dfft,
        3600.0f64,
    );
    CGlobals::PAO_Nkmax = sqrt(ecutoff1dfft);
    input_int(
        b"1DFFT.NumGridR\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::OneD_Grid,
        900 as ::core::ffi::c_int,
    );
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_30728: {
            if myid == Host_ID {
                'port_c_scope_30740: {
                    printf(b"unsupported:\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"simultaneuos specification of spin non-collinear\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"and orbital optimization\n\0" as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Solver == 4 as ::core::ffi::c_int
        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_30691: {
            if myid == Host_ID {
                'port_c_scope_30703: {
                    printf(b"unsupported:\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"simultaneuos specification of NEGF and orbital optimization\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Symmetrical\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"Free\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"Simple\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    input_string2int(
        b"orbitalOpt.InitCoes\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::SICnt_switch,
        3 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_int(
        b"orbitalOpt.scf.maxIter\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_SCF,
        40 as ::core::ffi::c_int,
    );
    input_int(
        b"orbitalOpt.Opt.maxIter\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_MD,
        100 as ::core::ffi::c_int,
    );
    input_int(
        b"orbitalOpt.per.MDIter\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_per_MDIter,
        1000000 as ::core::ffi::c_int,
    );
    input_double(
        b"orbitalOpt.criterion\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_criterion,
        1.0e-4f64,
    );
    input_double(
        b"orbitalOpt.SD.step\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_SD_step,
        0.001f64,
    );
    input_int(
        b"orbitalOpt.HistoryPulay\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_History,
        20 as ::core::ffi::c_int,
    );
    input_int(
        b"orbitalOpt.StartPulay\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_StartPulay,
        10 as ::core::ffi::c_int,
    );
    input_logical(
        b"orbitalOpt.Force.Skip\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::orbitalOpt_Force_Skip,
        0 as ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"DIIS\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"EF\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    input_string2int(
        b"orbitalOpt.Opt.Method\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::OrbOpt_OptMethod,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_double(
        b"orderN.HoppingRanges\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::BCR,
        7.0f64,
    );
    CGlobals::BCR = CGlobals::BCR / BohrR;
    input_int(
        b"orderN.NumHoppings\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::NOHS_L,
        2 as ::core::ffi::c_int,
    );
    if CGlobals::Solver == 2 as ::core::ffi::c_int
        || CGlobals::Solver == 3 as ::core::ffi::c_int
        || CGlobals::Solver == 4 as ::core::ffi::c_int
        || CGlobals::Solver == 7 as ::core::ffi::c_int
        || CGlobals::Solver == 9 as ::core::ffi::c_int
    {
        'port_c_scope_30475: {
            CGlobals::NOHS_L = 1 as ::core::ffi::c_int;
            CGlobals::BCR = 1.0f64;
        }
    }
    CGlobals::NOHS_C = CGlobals::NOHS_L;
    input_int(
        b"orderN.EC.Sub.Dim\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::EC_Sub_Dim,
        400 as ::core::ffi::c_int,
    );
    input_int(
        b"orderN.KrylovH.order\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::KrylovH_order,
        400 as ::core::ffi::c_int,
    );
    input_int(
        b"orderN.KrylovS.order\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::KrylovS_order,
        4 as ::core::ffi::c_int * CGlobals::KrylovH_order,
    );
    input_logical(
        b"orderN.Recalc.Buffer\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::recalc_EM,
        1 as ::core::ffi::c_int,
    );
    input_logical(
        b"orderN.Exact.Inverse.S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::EKC_Exact_invS_flag,
        1 as ::core::ffi::c_int,
    );
    input_logical(
        b"orderN.Expand.Core\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::EKC_expand_core_flag,
        1 as ::core::ffi::c_int,
    );
    input_logical(
        b"orderN.Inverse.S\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::EKC_invS_flag,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::EKC_Exact_invS_flag == 0 as ::core::ffi::c_int {
        'port_c_scope_30398: {
            CGlobals::EKC_invS_flag = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_30399: {
            CGlobals::EKC_invS_flag = 0 as ::core::ffi::c_int;
        }
    }
    CGlobals::orderN_FNAN_SNAN_flag = 0 as ::core::ffi::c_int;
    fp = input_find(b"<orderN.FNAN+SNAN\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_30280: {
            CGlobals::orderN_FNAN_SNAN_flag = 1 as ::core::ffi::c_int;
            'port_c_scope_30282: {
                i = 1 as ::core::ffi::c_int;
                while i <= CGlobals::atomnum {
                    'port_c_scope_30318: {
                        fscanf(
                            fp,
                            b"%i %i %i\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut j,
                            CGlobals::orderN_FNAN.offset(i as isize) as *mut ::core::ffi::c_int,
                            CGlobals::orderN_SNAN.offset(i as isize) as *mut ::core::ffi::c_int,
                        );
                        if i != j {
                            'port_c_scope_30322: {
                                if myid == Host_ID {
                                    'port_c_scope_30334: {
                                        printf(
                                            b"Format error for orderN.FNAN+SNAN\n\0" as *const u8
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
            if input_last(b"orderN.FNAN+SNAN>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_30285: {
                    po += 1;
                    if myid == Host_ID {
                        'port_c_scope_30298: {
                            printf(
                                b"Format error for orderN.FNAN+SNAN\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    input_int(
        b"orderN.RecursiveLevels\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::rlmax,
        10 as ::core::ffi::c_int,
    );
    CGlobals::List_YOUSO[3 as ::core::ffi::c_int as usize] =
        CGlobals::rlmax + 3 as ::core::ffi::c_int;
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"NO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"SQRT\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    input_string2int(
        b"orderN.TerminatorType\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::T_switch,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Recursion\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"Divide\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    input_string2int(
        b"orderN.InverseSolver\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::IS_switch,
        2 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_int(
        b"orderN.InvRecursiveLevels\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::rlmax_IS,
        30 as ::core::ffi::c_int,
    );
    CGlobals::List_YOUSO[9 as ::core::ffi::c_int as usize] =
        CGlobals::rlmax_IS + 3 as ::core::ffi::c_int;
    input_double(
        b"orderN.ChargeDeviation\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CN_Error,
        1.0e-7f64,
    );
    input_double(
        b"orderN.InitChemPot\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ChemP,
        -3.0f64,
    );
    CGlobals::ChemP = CGlobals::ChemP / eV2Hartree;
    input_int(
        b"orderN.AvNumTerminater\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Av_num,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"orderN.NumPoles\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::POLES,
        10 as ::core::ffi::c_int,
    );
    input_logical(
        b"MO.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MO_fileout,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"num.HOMOs\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::num_HOMOs,
        1 as ::core::ffi::c_int,
    );
    input_int(
        b"num.LUMOs\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::num_LUMOs,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::MO_fileout == 0 as ::core::ffi::c_int {
        'port_c_scope_30088: {
            CGlobals::num_HOMOs = 1 as ::core::ffi::c_int;
            CGlobals::num_LUMOs = 1 as ::core::ffi::c_int;
        }
    }
    if CGlobals::Solver != 2 as ::core::ffi::c_int
        && CGlobals::Solver != 3 as ::core::ffi::c_int
        && CGlobals::Solver != 7 as ::core::ffi::c_int
        && CGlobals::MO_fileout == 1 as ::core::ffi::c_int
    {
        'port_c_scope_29934: {
            s_vec[0 as ::core::ffi::c_int as usize] = b"Recursion\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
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
            s_vec[6 as ::core::ffi::c_int as usize] = b"Cluster-DIIS\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            s_vec[7 as ::core::ffi::c_int as usize] =
                b"Krylov\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[8 as ::core::ffi::c_int as usize] = b"Cluster2\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            s_vec[9 as ::core::ffi::c_int as usize] =
                b"EGAC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[10 as ::core::ffi::c_int as usize] =
                b"DC-LNO\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[11 as ::core::ffi::c_int as usize] = b"Cluster-LNO\0" as *const u8
                as *const ::core::ffi::c_char
                as *mut ::core::ffi::c_char;
            printf(
                b"MO.fileout=ON is not supported in case of scf.EigenvalueSolver=%s\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                s_vec[(CGlobals::Solver - 1 as ::core::ffi::c_int) as usize],
            );
            printf(b"MO.fileout is changed to OFF\n\0" as *const u8 as *const ::core::ffi::c_char);
            CGlobals::MO_fileout = 0 as ::core::ffi::c_int;
        }
    }
    if (CGlobals::Solver == 2 as ::core::ffi::c_int
        || CGlobals::Solver == 3 as ::core::ffi::c_int
        || CGlobals::Solver == 7 as ::core::ffi::c_int)
        && CGlobals::MO_fileout == 1 as ::core::ffi::c_int
    {
        'port_c_scope_29882: {
            CGlobals::List_YOUSO[31 as ::core::ffi::c_int as usize] = CGlobals::num_HOMOs;
            CGlobals::List_YOUSO[32 as ::core::ffi::c_int as usize] = CGlobals::num_LUMOs;
        }
    } else {
        'port_c_scope_29883: {
            CGlobals::List_YOUSO[31 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            CGlobals::List_YOUSO[32 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    }
    input_int(
        b"MO.Nkpoint\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MO_Nkpoint,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::MO_Nkpoint < 0 as ::core::ffi::c_int {
        'port_c_scope_29860: {
            printf(b"MO_Nkpoint must be positive.\n\0" as *const u8 as *const ::core::ffi::c_char);
            po += 1;
        }
    }
    if CGlobals::MO_fileout != 0
        && CGlobals::Solver == 2 as ::core::ffi::c_int
        && CGlobals::MO_Nkpoint != 1 as ::core::ffi::c_int
    {
        'port_c_scope_29826: {
            if myid == Host_ID {
                'port_c_scope_29838: {
                    printf(
                        b"MO.Nkpoint should be 1 for the cluster calculation.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if (CGlobals::Solver == 2 as ::core::ffi::c_int
        || CGlobals::Solver == 3 as ::core::ffi::c_int
        || CGlobals::Solver == 7 as ::core::ffi::c_int)
        && CGlobals::MO_fileout == 1 as ::core::ffi::c_int
    {
        'port_c_scope_29789: {
            CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] = CGlobals::MO_Nkpoint;
        }
    } else {
        'port_c_scope_29790: {
            CGlobals::List_YOUSO[33 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
        }
    }
    Allocate_Arrays(5 as ::core::ffi::c_int);
    fp = input_find(b"<MO.kpoint\0" as *const u8 as *const ::core::ffi::c_char);
    if !fp.is_null() {
        'port_c_scope_28888: {
            'port_c_scope_28889: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::MO_Nkpoint {
                    'port_c_scope_29686: {
                        fscanf(
                            fp,
                            b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                            (*CGlobals::MO_kpoint.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::MO_kpoint.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                            (*CGlobals::MO_kpoint.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                as *mut ::core::ffi::c_double,
                        );
                        if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                            'port_c_scope_29690: {
                                printf(
                                    b"<Input_std>  MO_kpoint %2d  %10.6f  %10.6f  %10.6f\n\0"
                                        as *const u8
                                        as *const ::core::ffi::c_char,
                                    i,
                                    *(*CGlobals::MO_kpoint.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::MO_kpoint.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize),
                                    *(*CGlobals::MO_kpoint.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize),
                                );
                            }
                        }
                    }
                    i += 1;
                }
            }
            if input_last(b"MO.kpoint>\0" as *const u8 as *const ::core::ffi::c_char) == 0 {
                'port_c_scope_29668: {
                    printf(
                        b"Format error for MO.kpoint\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            if CGlobals::Band_kPathUnit != 0 {
                'port_c_scope_28893: {
                    kpoint_changeunit(
                        &raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4],
                        &raw mut CGlobals::Band_UnitCell as *mut [::core::ffi::c_double; 4],
                        CGlobals::MO_Nkpoint,
                        CGlobals::MO_kpoint,
                    );
                }
            }
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"on1\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"on2\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"on3\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[4 as ::core::ffi::c_int as usize] =
        b"on4\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    i_vec[4 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    input_string2int(
        b"NBO.switch\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::NBO_switch,
        5 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    if CGlobals::NBO_switch != 0 as ::core::ffi::c_int {
        'port_c_scope_28506: {
            input_logical(
                b"NAO.only\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::NAO_only,
                1 as ::core::ffi::c_int,
            );
            input_double(
                b"NAO.threshold\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::NAO_Occ_or_Ryd,
                0.85f64,
            );
            input_int(
                b"NBO.Num.CenterAtoms\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Num_NBO_FCenter,
                1 as ::core::ffi::c_int,
            );
            if CGlobals::Num_NBO_FCenter < 0 as ::core::ffi::c_int {
                'port_c_scope_28764: {
                    printf(
                        b"NBO.Num.CenterAtoms must be positive.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            if CGlobals::Num_NBO_FCenter > CGlobals::atomnum {
                'port_c_scope_28748: {
                    printf(
                        b"NBO ERROR: NBO.Num.CenterAtoms should be less than the total number of atoms.\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            Allocate_Arrays(11 as ::core::ffi::c_int);
            fp = input_find(b"<NBO.CenterAtoms\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_28648: {
                    'port_c_scope_28649: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Num_NBO_FCenter {
                            'port_c_scope_28653: {
                                fscanf(
                                    fp,
                                    b"%d\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::NBO_FCenter.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                                if *CGlobals::NBO_FCenter.offset(i as isize)
                                    <= 0 as ::core::ffi::c_int
                                    || *CGlobals::NBO_FCenter.offset(i as isize) > CGlobals::atomnum
                                {
                                    'port_c_scope_28682: {
                                        printf(
                                            b"NBO ERROR: Index of center atom is wrong.\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        po += 1;
                                    }
                                }
                                if 0 as ::core::ffi::c_int <= CGlobals::level_stdout
                                    && myid == Host_ID
                                {
                                    'port_c_scope_28658: {
                                        printf(
                                            b"<Input_std>  NBO_Center %d : %d \n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            i,
                                            *CGlobals::NBO_FCenter.offset(i as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                }
            }
            input_logical(
                b"NHO.fileout\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::NHO_fileout,
                0 as ::core::ffi::c_int,
            );
            input_logical(
                b"NBO.fileout\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::NBO_fileout,
                0 as ::core::ffi::c_int,
            );
            input_logical(
                b"NBO.SmallCell.Switch\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::NBO_SmallCell_Switch,
                0 as ::core::ffi::c_int,
            );
            fp = input_find(b"<NBO.SmallCell\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_28519: {
                    'port_c_scope_28520: {
                        i = 1 as ::core::ffi::c_int;
                        while i <= 3 as ::core::ffi::c_int {
                            'port_c_scope_28541: {
                                fscanf(
                                    fp,
                                    b"%lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (&raw mut *(&raw mut CGlobals::NBO_SmallCellFrac
                                        as *mut [::core::ffi::c_double; 3])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (&raw mut *(&raw mut CGlobals::NBO_SmallCellFrac
                                        as *mut [::core::ffi::c_double; 3])
                                        .offset(i as isize)
                                        as *mut ::core::ffi::c_double)
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                if 1 as ::core::ffi::c_int <= CGlobals::level_stdout
                                    && myid == Host_ID
                                {
                                    'port_c_scope_28545: {
                                        printf(
                                            b"<Input_std>  NBO_SmallCell %10.6f %10.6f \n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                            CGlobals::NBO_SmallCellFrac[i as usize]
                                                [1 as ::core::ffi::c_int as usize],
                                            CGlobals::NBO_SmallCellFrac[i as usize]
                                                [2 as ::core::ffi::c_int as usize],
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"NBO.SmallCell>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_28523: {
                            printf(
                                b"Format error for NBO.SmallCell\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    input_logical(
        b"Unfolding.Electronic.Band\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::unfold_electronic_band,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::unfold_electronic_band == 1 as ::core::ffi::c_int {
        'port_c_scope_27490: {
            CGlobals::unfold_abc = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_27492: {
                i = 0 as ::core::ffi::c_int;
                while i < 3 as ::core::ffi::c_int {
                    let fresh14 = &raw mut *CGlobals::unfold_abc.offset(i as isize);
                    *fresh14 = malloc(
                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                            .wrapping_mul(3 as size_t),
                    ) as *mut ::core::ffi::c_double;
                    i += 1;
                }
            }
            fp = input_find(
                b"<Unfolding.ReferenceVectors\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_28224: {
                    'port_c_scope_28302: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int {
                            'port_c_scope_28404: {
                                fscanf(
                                    fp,
                                    b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    (*CGlobals::unfold_abc.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::unfold_abc.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::unfold_abc.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"Unfolding.ReferenceVectors>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_28386: {
                            printf(
                                b"Format error in Unfolding.ReferenceVectors\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                    if CGlobals::unitvector_unit == 0 as ::core::ffi::c_int {
                        'port_c_scope_28306: {
                            'port_c_scope_28307: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    'port_c_scope_28311: {
                                        *(*CGlobals::unfold_abc.offset(i as isize))
                                            .offset(0 as ::core::ffi::c_int as isize) =
                                            *(*CGlobals::unfold_abc.offset(i as isize))
                                                .offset(0 as ::core::ffi::c_int as isize)
                                                / BohrR;
                                        *(*CGlobals::unfold_abc.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize) =
                                            *(*CGlobals::unfold_abc.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                / BohrR;
                                        *(*CGlobals::unfold_abc.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize) =
                                            *(*CGlobals::unfold_abc.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize)
                                                / BohrR;
                                    }
                                    i += 1;
                                }
                            }
                        }
                    }
                }
            } else {
                'port_c_scope_28225: {
                    'port_c_scope_28226: {
                        i = 0 as ::core::ffi::c_int;
                        while i < 3 as ::core::ffi::c_int {
                            'port_c_scope_28230: {
                                *(*CGlobals::unfold_abc.offset(i as isize))
                                    .offset(0 as ::core::ffi::c_int as isize) = CGlobals::tv
                                    [(i + 1 as ::core::ffi::c_int) as usize]
                                    [1 as ::core::ffi::c_int as usize];
                                *(*CGlobals::unfold_abc.offset(i as isize))
                                    .offset(1 as ::core::ffi::c_int as isize) = CGlobals::tv
                                    [(i + 1 as ::core::ffi::c_int) as usize]
                                    [2 as ::core::ffi::c_int as usize];
                                *(*CGlobals::unfold_abc.offset(i as isize))
                                    .offset(2 as ::core::ffi::c_int as isize) = CGlobals::tv
                                    [(i + 1 as ::core::ffi::c_int) as usize]
                                    [3 as ::core::ffi::c_int as usize];
                            }
                            i += 1;
                        }
                    }
                }
            }
            CGlobals::flag_unfold_origin = 0 as ::core::ffi::c_int;
            CGlobals::unfold_origin = malloc(
                (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                    .wrapping_mul(3 as size_t),
            ) as *mut ::core::ffi::c_double;
            fp = input_find(
                b"<Unfolding.Referenceorigin\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_28093: {
                    fscanf(
                        fp,
                        b"%lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                        CGlobals::unfold_origin.offset(0 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        CGlobals::unfold_origin.offset(1 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                        CGlobals::unfold_origin.offset(2 as ::core::ffi::c_int as isize)
                            as *mut ::core::ffi::c_double,
                    );
                    if input_last(
                        b"Unfolding.Referenceorigin>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_28160: {
                            printf(
                                b"Format error in Unfolding.Referenceorigin\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                    if CGlobals::unitvector_unit == 0 as ::core::ffi::c_int {
                        'port_c_scope_28129: {
                            'port_c_scope_28130: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 3 as ::core::ffi::c_int {
                                    *CGlobals::unfold_origin.offset(i as isize) =
                                        *CGlobals::unfold_origin.offset(i as isize) / BohrR;
                                    i += 1;
                                }
                            }
                        }
                    }
                    CGlobals::flag_unfold_origin = 1 as ::core::ffi::c_int;
                }
            } else {
                'port_c_scope_28094: {
                    *CGlobals::unfold_origin.offset(0 as ::core::ffi::c_int as isize) =
                        -0.9999900023114f64;
                    *CGlobals::unfold_origin.offset(1 as ::core::ffi::c_int as isize) =
                        -0.9999900047614f64;
                    *CGlobals::unfold_origin.offset(2 as ::core::ffi::c_int as isize) =
                        -0.9999900058914f64;
                }
            }
            input_double(
                b"Unfolding.LowerBound\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::unfold_lbound,
                -10.0f64,
            );
            input_double(
                b"Unfolding.UpperBound\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::unfold_ubound,
                10.0f64,
            );
            if CGlobals::unfold_lbound >= CGlobals::unfold_ubound {
                'port_c_scope_28060: {
                    printf(
                        b"Unfolding: Lower bound must be lower than the upper bound.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            CGlobals::unfold_lbound = CGlobals::unfold_lbound / eV2Hartree;
            CGlobals::unfold_ubound = CGlobals::unfold_ubound / eV2Hartree;
            CGlobals::unfold_mapN2n = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::atomnum as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<Unfolding.Map\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_27922: {
                    'port_c_scope_27946: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::atomnum {
                            'port_c_scope_27968: {
                                fscanf(
                                    fp,
                                    b"%i %i\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    CGlobals::unfold_mapN2n.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                                if j != i + 1 as ::core::ffi::c_int
                                    || *CGlobals::unfold_mapN2n.offset(i as isize)
                                        < 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_27972: {
                                        printf(
                                            b"Format error in Unfolding.Map! (Values cannot be negative.)\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        po += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Unfolding.Map>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_27949: {
                            printf(
                                b"Format error in Unfolding.Map\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            } else {
                'port_c_scope_27923: {
                    'port_c_scope_27924: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::atomnum {
                            *CGlobals::unfold_mapN2n.offset(i as isize) = i;
                            i += 1;
                        }
                    }
                }
            }
            if CGlobals::Solver != 2 as ::core::ffi::c_int
                && CGlobals::Solver != 3 as ::core::ffi::c_int
            {
                'port_c_scope_27777: {
                    s_vec[0 as ::core::ffi::c_int as usize] = b"Recursion\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[1 as ::core::ffi::c_int as usize] = b"Cluster\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[2 as ::core::ffi::c_int as usize] = b"Band\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[3 as ::core::ffi::c_int as usize] = b"NEGF\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[4 as ::core::ffi::c_int as usize] = b"DC\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[5 as ::core::ffi::c_int as usize] = b"GDC\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[6 as ::core::ffi::c_int as usize] = b"Cluster-DIIS\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[7 as ::core::ffi::c_int as usize] = b"Kryloqv\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[8 as ::core::ffi::c_int as usize] = b"Cluster2\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[9 as ::core::ffi::c_int as usize] = b"EGAC\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[10 as ::core::ffi::c_int as usize] = b"DC-LNO\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    s_vec[11 as ::core::ffi::c_int as usize] = b"Cluster-LNO\0" as *const u8
                        as *const ::core::ffi::c_char
                        as *mut ::core::ffi::c_char;
                    printf(
                        b"Unfolding.fileout=ON is not supported in case of scf.EigenvalueSolver=%s\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                        s_vec[(CGlobals::Solver - 1 as ::core::ffi::c_int) as usize],
                    );
                    printf(
                        b"Unfolding.fileout is changed to OFF\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    CGlobals::unfold_electronic_band = 0 as ::core::ffi::c_int;
                }
            }
            input_int(
                b"Unfolding.Nkpoint\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::unfold_Nkpoint,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::unfold_Nkpoint < 0 as ::core::ffi::c_int {
                'port_c_scope_27755: {
                    printf(
                        b"Unfolding.Nkpoint must be positive.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            input_int(
                b"Unfolding.desired_totalnkpt\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::unfold_nkpts,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::unfold_nkpts < 0 as ::core::ffi::c_int {
                'port_c_scope_27732: {
                    printf(
                        b"Unfolding.desired_totalnkpt must be positive.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    po += 1;
                }
            }
            CGlobals::unfold_kpoint = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul((CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_double;
            'port_c_scope_27510: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
                    'port_c_scope_27690: {
                        let fresh15 = &raw mut *CGlobals::unfold_kpoint.offset(i as isize);
                        *fresh15 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                .wrapping_mul(4 as size_t),
                        ) as *mut ::core::ffi::c_double;
                    }
                    i += 1;
                }
            }
            CGlobals::unfold_kpoint_name = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                    .wrapping_mul((CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int) as size_t),
            ) as *mut *mut ::core::ffi::c_char;
            'port_c_scope_27512: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::unfold_Nkpoint + 1 as ::core::ffi::c_int {
                    'port_c_scope_27646: {
                        let fresh16 = &raw mut *CGlobals::unfold_kpoint_name.offset(i as isize);
                        *fresh16 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_char>() as size_t)
                                .wrapping_mul(YOUSO10 as size_t),
                        ) as *mut ::core::ffi::c_char;
                    }
                    i += 1;
                }
            }
            fp = input_find(b"<Unfolding.kpoint\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_27515: {
                    'port_c_scope_27516: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::unfold_Nkpoint {
                            'port_c_scope_27537: {
                                fscanf(
                                    fp,
                                    b"%s %lf %lf %lf\0" as *const u8 as *const ::core::ffi::c_char,
                                    *CGlobals::unfold_kpoint_name.offset(i as isize),
                                    (*CGlobals::unfold_kpoint.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::unfold_kpoint.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                    (*CGlobals::unfold_kpoint.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                );
                                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                                    'port_c_scope_27541: {
                                        printf(
                                            b"<Input_std>  Unfolding.kpoint %2d  %10.6f  %10.6f  %10.6f\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            i,
                                            *(*CGlobals::unfold_kpoint.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                            *(*CGlobals::unfold_kpoint.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                            *(*CGlobals::unfold_kpoint.offset(i as isize))
                                                .offset(3 as ::core::ffi::c_int as isize),
                                        );
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"Unfolding.kpoint>\0" as *const u8 as *const ::core::ffi::c_char)
                        == 0
                    {
                        'port_c_scope_27519: {
                            printf(
                                b"Format error for Unfolding.kpoint\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    'port_c_scope_11369: {
        CGlobals::UnfoldBand_kpath = ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
        CGlobals::UnfoldBand_kname = ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_char>();
        CGlobals::UnfoldBand_N_perpath = ::core::ptr::null_mut::<::core::ffi::c_int>();
        input_int(
            b"UnfoldBand.Nkpath\0" as *const u8 as *const ::core::ffi::c_char,
            &raw mut CGlobals::UnfoldBand_Nkpath,
            0 as ::core::ffi::c_int,
        );
        if 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
            printf(
                b"UnfoldBand.Nkpath=%d\n\0" as *const u8 as *const ::core::ffi::c_char,
                CGlobals::UnfoldBand_Nkpath,
            );
        }
        if CGlobals::UnfoldBand_Nkpath > 0 as ::core::ffi::c_int {
            'port_c_scope_26939: {
                CGlobals::UnfoldBand_N_perpath = malloc(
                    (::core::mem::size_of::<::core::ffi::c_int>() as size_t).wrapping_mul(
                        (CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int) as size_t,
                    ),
                ) as *mut ::core::ffi::c_int;
                'port_c_scope_26941: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int {
                        *CGlobals::UnfoldBand_N_perpath.offset(i as isize) =
                            0 as ::core::ffi::c_int;
                        i += 1;
                    }
                }
                CGlobals::UnfoldBand_kpath = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                        .wrapping_mul(
                            (CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int) as size_t,
                        ),
                )
                    as *mut *mut *mut ::core::ffi::c_double;
                'port_c_scope_26943: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int {
                        'port_c_scope_27312: {
                            let fresh17 = &raw mut *CGlobals::UnfoldBand_kpath.offset(i as isize);
                            *fresh17 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_double;
                            'port_c_scope_27314: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_27318: {
                                        let fresh18 = &raw mut *(*CGlobals::UnfoldBand_kpath
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        *fresh18 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(4 as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        'port_c_scope_27320: {
                                            k = 0 as ::core::ffi::c_int;
                                            while k < 4 as ::core::ffi::c_int {
                                                *(*(*CGlobals::UnfoldBand_kpath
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
                CGlobals::UnfoldBand_kname = malloc(
                    (::core::mem::size_of::<*mut *mut ::core::ffi::c_char>() as size_t)
                        .wrapping_mul(
                            (CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int) as size_t,
                        ),
                )
                    as *mut *mut *mut ::core::ffi::c_char;
                'port_c_scope_26945: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::UnfoldBand_Nkpath + 1 as ::core::ffi::c_int {
                        'port_c_scope_27237: {
                            let fresh19 = &raw mut *CGlobals::UnfoldBand_kname.offset(i as isize);
                            *fresh19 = malloc(
                                (::core::mem::size_of::<*mut ::core::ffi::c_char>() as size_t)
                                    .wrapping_mul(3 as size_t),
                            )
                                as *mut *mut ::core::ffi::c_char;
                            'port_c_scope_27239: {
                                j = 0 as ::core::ffi::c_int;
                                while j < 3 as ::core::ffi::c_int {
                                    'port_c_scope_27243: {
                                        let fresh20 = &raw mut *(*CGlobals::UnfoldBand_kname
                                            .offset(i as isize))
                                        .offset(j as isize);
                                        *fresh20 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_char>()
                                                as size_t)
                                                .wrapping_mul(YOUSO10 as size_t),
                                        )
                                            as *mut ::core::ffi::c_char;
                                    }
                                    j += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
                if myid == Host_ID && 2 as ::core::ffi::c_int <= CGlobals::level_stdout {
                    printf(b"kpath\n\0" as *const u8 as *const ::core::ffi::c_char);
                }
                fp = input_find(b"<UnfoldBand.kpath\0" as *const u8 as *const ::core::ffi::c_char);
                if !fp.is_null() {
                    'port_c_scope_26949: {
                        'port_c_scope_26965: {
                            i = 1 as ::core::ffi::c_int;
                            while i <= CGlobals::UnfoldBand_Nkpath {
                                'port_c_scope_26990: {
                                    fscanf(
                                        fp,
                                        b"%lf %lf %lf %lf %lf %lf %s %s\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        (*(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*(*CGlobals::UnfoldBand_kpath.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                    );
                                    if myid == Host_ID
                                        && 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                                    {
                                        'port_c_scope_26994: {
                                            printf(
                                                b"(%lf %lf %lf) (%lf %lf %lf) %s %s\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                                *(*(*CGlobals::UnfoldBand_kpath
                                                    .offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*CGlobals::UnfoldBand_kpath
                                                    .offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                                *(*(*CGlobals::UnfoldBand_kpath
                                                    .offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize),
                                                *(*(*CGlobals::UnfoldBand_kpath
                                                    .offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(1 as ::core::ffi::c_int as isize),
                                                *(*(*CGlobals::UnfoldBand_kpath
                                                    .offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(2 as ::core::ffi::c_int as isize),
                                                *(*(*CGlobals::UnfoldBand_kpath
                                                    .offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize))
                                                .offset(3 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize),
                                                *(*CGlobals::UnfoldBand_kname.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize),
                                            );
                                        }
                                    }
                                }
                                i += 1;
                            }
                        }
                        if input_last(
                            b"UnfoldBand.kpath>\0" as *const u8 as *const ::core::ffi::c_char,
                        ) == 0
                        {
                            'port_c_scope_26972: {
                                printf(
                                    b"Format error near UnfoldBand.kpath>\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                                po += 1;
                            }
                        }
                        CGlobals::UnfoldBand_path_flag = 1 as ::core::ffi::c_int;
                    }
                } else {
                    'port_c_scope_26950: {
                        CGlobals::UnfoldBand_path_flag = 0 as ::core::ffi::c_int;
                        printf(
                            b"<UnfoldBand.kpath is necessary.\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        po += 1;
                    }
                }
            }
        }
    }
    s_vec[0 as ::core::ffi::c_int as usize] =
        b"Off\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[1 as ::core::ffi::c_int as usize] =
        b"On\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[2 as ::core::ffi::c_int as usize] =
        b"window\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    s_vec[3 as ::core::ffi::c_int as usize] =
        b"mu\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
    i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    i_vec[3 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    input_string2int(
        b"DM.export\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::flag_export_DM,
        4 as ::core::ffi::c_int,
        &raw mut s_vec as *mut *mut ::core::ffi::c_char,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_logical(
        b"DM.specify.energy.range\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::flag_energy_range_DM,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::flag_export_DM > 0 as ::core::ffi::c_int {
        'port_c_scope_26797: {
            r_vec[0 as ::core::ffi::c_int as usize] = -10.0f64;
            r_vec[1 as ::core::ffi::c_int as usize] = 10.0f64;
            input_doublev(
                b"DM.energy.range\0" as *const u8 as *const ::core::ffi::c_char,
                2 as ::core::ffi::c_int,
                &raw mut CGlobals::DM_energy_range as *mut ::core::ffi::c_double,
                &raw mut r_vec as *mut ::core::ffi::c_double,
            );
            CGlobals::DM_energy_range[0 as ::core::ffi::c_int as usize] =
                CGlobals::DM_energy_range[0 as ::core::ffi::c_int as usize] / eV2Hartree;
            CGlobals::DM_energy_range[1 as ::core::ffi::c_int as usize] =
                CGlobals::DM_energy_range[1 as ::core::ffi::c_int as usize] / eV2Hartree;
        }
    }
    input_double(
        b"DM.energy.broadening\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DM_energy_broadening,
        300 as ::core::ffi::c_int as ::core::ffi::c_double * kB,
    );
    input_double(
        b"DM.energy.broadening.upper\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DM_energy_broadening_upper,
        CGlobals::DM_energy_broadening,
    );
    CGlobals::DM_tilde_Beta_upper = 1.0f64 / CGlobals::DM_energy_broadening_upper;
    input_double(
        b"DM.energy.broadening.lower\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DM_energy_broadening_lower,
        CGlobals::DM_energy_broadening,
    );
    CGlobals::DM_tilde_Beta_lower = 1.0f64 / CGlobals::DM_energy_broadening_lower;
    input_logical(
        b"empty.occupation.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::empty_occupation_flag,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::empty_occupation_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_26639: {
            input_int(
                b"empty.occupation.num\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::empty_occupation_num,
                0 as ::core::ffi::c_int,
            );
            CGlobals::empty_occupation_spin = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::empty_occupation_num as size_t),
            ) as *mut ::core::ffi::c_int;
            CGlobals::empty_occupation_orbital = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::empty_occupation_num as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(
                b"<empty.occupation.orbitals\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_26645: {
                    'port_c_scope_26646: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::empty_occupation_num {
                            'port_c_scope_26667: {
                                fscanf(
                                    fp,
                                    b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::empty_occupation_spin.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    CGlobals::empty_occupation_orbital.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"empty.occupation.orbitals>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_26649: {
                            printf(
                                b"Format error for empty.occupation.orbitals\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    input_logical(
        b"empty.states.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::empty_states_flag,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::empty_occupation_flag == 1 as ::core::ffi::c_int
        && CGlobals::empty_states_flag == 1 as ::core::ffi::c_int
    {
        'port_c_scope_26599: {
            if myid == Host_ID {
                'port_c_scope_26602: {
                    printf(
                        b"empty.occupation.flag and empty.states.flag are mutually exclusive. Check your input file.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::empty_states_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_26168: {
            let mut empty_states_orbitals: [::core::ffi::c_char; 500] = [0; 500];
            let mut c0: ::core::ffi::c_char = 0;
            let mut c1: ::core::ffi::c_char = 0;
            let mut cstr: [::core::ffi::c_char; 1500] = [0; 1500];
            let mut num: ::core::ffi::c_int = 0;
            let mut l0: ::core::ffi::c_int = 0;
            fp = input_find(b"<empty.states.orbitals\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_26544: {
                    fscanf(
                        fp,
                        b"%d %s %s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::empty_states_atom,
                        &raw mut Species as *mut ::core::ffi::c_char,
                        &raw mut empty_states_orbitals as *mut ::core::ffi::c_char,
                    );
                    if input_last(
                        b"empty.states.orbitals>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_26548: {
                            if myid == Host_ID {
                                'port_c_scope_26554: {
                                    printf(
                                        b"Format error for empty.states.orbitals\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            po += 1;
                        }
                    }
                }
            }
            i = Species2int(&raw mut Species as *mut ::core::ffi::c_char);
            if i != *CGlobals::WhatSpecies.offset(CGlobals::empty_states_atom as isize) {
                'port_c_scope_26401: {
                    if myid == Host_ID {
                        'port_c_scope_26404: {
                            printf(
                                b"Species in empty.states.orbitals is not consistent with Atoms.SpeciesAndCoordinates.\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            c0 = empty_states_orbitals[0 as ::core::ffi::c_int as usize];
            c1 = empty_states_orbitals[1 as ::core::ffi::c_int as usize];
            if c0 as ::core::ffi::c_int == 's' as i32 {
                l0 = 0 as ::core::ffi::c_int;
            } else if c0 as ::core::ffi::c_int == 'p' as i32 {
                l0 = 1 as ::core::ffi::c_int;
            } else if c0 as ::core::ffi::c_int == 'd' as i32 {
                l0 = 2 as ::core::ffi::c_int;
            } else if c0 as ::core::ffi::c_int == 'f' as i32 {
                l0 = 3 as ::core::ffi::c_int;
            } else if c0 as ::core::ffi::c_int == 'g' as i32 {
                l0 = 4 as ::core::ffi::c_int;
            } else {
                'port_c_scope_26327: {
                    if myid == Host_ID {
                        'port_c_scope_26330: {
                            printf(
                                b"Wrong orbital in empty.states.orbitals (1).\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            cstr[0 as ::core::ffi::c_int as usize] = c1;
            cstr[1 as ::core::ffi::c_int as usize] = '\0' as i32 as ::core::ffi::c_char;
            j = atoi(&raw mut cstr as *mut ::core::ffi::c_char);
            if *(*CGlobals::Spe_Num_Basis.offset(i as isize)).offset(l0 as isize) < j {
                'port_c_scope_26254: {
                    if myid == Host_ID {
                        'port_c_scope_26257: {
                            printf(
                                b"Wrong orbital in empty.states.orbitals (2).\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            num = 0 as ::core::ffi::c_int;
            'port_c_scope_26183: {
                l = 0 as ::core::ffi::c_int;
                while l < l0 {
                    'port_c_scope_26220: {
                        num += (2 as ::core::ffi::c_int * l + 1 as ::core::ffi::c_int)
                            * *(*CGlobals::Spe_Num_Basis.offset(i as isize)).offset(l as isize);
                    }
                    l += 1;
                }
            }
            num += (2 as ::core::ffi::c_int * l0 + 1 as ::core::ffi::c_int)
                * (j - 1 as ::core::ffi::c_int);
            CGlobals::empty_states_orbitals_sidx = num;
            CGlobals::empty_states_orbitals_num =
                2 as ::core::ffi::c_int * l0 + 1 as ::core::ffi::c_int;
        }
    }
    input_logical(
        b"OutData.bin.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::OutData_bin_flag,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"CntOrb.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::CntOrb_fileout,
        0 as ::core::ffi::c_int,
    );
    if !(CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
        && CGlobals::RCnt_switch == 1 as ::core::ffi::c_int)
        && CGlobals::CntOrb_fileout == 1 as ::core::ffi::c_int
    {
        'port_c_scope_26125: {
            printf(
                b"CntOrb.fileout=on is valid in case of orbitalOpt.Method=Restricted or Speciese\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            po += 1;
        }
    }
    if CGlobals::CntOrb_fileout == 1 as ::core::ffi::c_int {
        'port_c_scope_26010: {
            input_int(
                b"Num.CntOrb.Atoms\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Num_CntOrb_Atoms,
                1 as ::core::ffi::c_int,
            );
            CGlobals::CntOrb_Atoms = malloc(
                (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Num_CntOrb_Atoms as size_t),
            ) as *mut ::core::ffi::c_int;
            fp = input_find(b"<Atoms.Cont.Orbitals\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_26015: {
                    'port_c_scope_26016: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::Num_CntOrb_Atoms {
                            'port_c_scope_26038: {
                                fscanf(
                                    fp,
                                    b"%i\0" as *const u8 as *const ::core::ffi::c_char,
                                    CGlobals::CntOrb_Atoms.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                                if *CGlobals::CntOrb_Atoms.offset(i as isize)
                                    < 1 as ::core::ffi::c_int
                                    || CGlobals::atomnum
                                        < *CGlobals::CntOrb_Atoms.offset(i as isize)
                                {
                                    'port_c_scope_26042: {
                                        printf(
                                            b"Invalid atom in <Atoms.Cont.Orbitals\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        po += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(
                        b"Atoms.Cont.Orbitals>\0" as *const u8 as *const ::core::ffi::c_char,
                    ) == 0
                    {
                        'port_c_scope_26019: {
                            printf(
                                b"Format error for Atoms.Cont.Orbitals\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    r_vec[0 as ::core::ffi::c_int as usize] = 0.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 0.0f64;
    r_vec[2 as ::core::ffi::c_int as usize] = 0.0f64;
    input_doublev(
        b"scf.Electric.Field\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::E_Field as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    if 1.0e-50f64 < fabs(CGlobals::E_Field[0 as ::core::ffi::c_int as usize])
        || 1.0e-50f64 < fabs(CGlobals::E_Field[1 as ::core::ffi::c_int as usize])
        || 1.0e-50f64 < fabs(CGlobals::E_Field[2 as ::core::ffi::c_int as usize])
    {
        'port_c_scope_25565: {
            CGlobals::E_Field_switch = 1 as ::core::ffi::c_int;
            length = sqrt(Dot_Product(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(1 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            ));
            x = CGlobals::E_Field[0 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                / length;
            y = CGlobals::E_Field[0 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                / length;
            z = CGlobals::E_Field[0 as ::core::ffi::c_int as usize]
                * CGlobals::tv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                / length;
            length = sqrt(Dot_Product(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(2 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            ));
            x += CGlobals::E_Field[1 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                / length;
            y += CGlobals::E_Field[1 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                / length;
            z += CGlobals::E_Field[1 as ::core::ffi::c_int as usize]
                * CGlobals::tv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                / length;
            length = sqrt(Dot_Product(
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
                &raw mut *(&raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4])
                    .offset(3 as ::core::ffi::c_int as isize)
                    as *mut ::core::ffi::c_double,
            ));
            x += CGlobals::E_Field[2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
                / length;
            y += CGlobals::E_Field[2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
                / length;
            z += CGlobals::E_Field[2 as ::core::ffi::c_int as usize]
                * CGlobals::tv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
                / length;
            length = sqrt(x * x + y * y + z * z);
            x = x / length;
            y = y / length;
            z = z / length;
            if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
                'port_c_scope_25635: {
                    printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    printf(
                        b"<Applied External Electric Field>\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"  direction (x, y, z)  = %10.5f %10.5f %10.5f\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        x,
                        y,
                        z,
                    );
                    printf(
                        b"  magnitude (10^9 V/m) = %10.5f\n\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        length,
                    );
                }
            }
            CGlobals::E_Field[0 as ::core::ffi::c_int as usize] =
                0.1944688f64 * 0.01f64 * CGlobals::E_Field[0 as ::core::ffi::c_int as usize];
            CGlobals::E_Field[1 as ::core::ffi::c_int as usize] =
                0.1944688f64 * 0.01f64 * CGlobals::E_Field[1 as ::core::ffi::c_int as usize];
            CGlobals::E_Field[2 as ::core::ffi::c_int as usize] =
                0.1944688f64 * 0.01f64 * CGlobals::E_Field[2 as ::core::ffi::c_int as usize];
        }
    } else {
        'port_c_scope_25566: {
            CGlobals::E_Field_switch = 0 as ::core::ffi::c_int;
        }
    }
    input_logical(
        b"Dos.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Dos_fileout,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"DosGauss.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DosGauss_fileout,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"DosGauss.Num.Mesh\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DosGauss_Num_Mesh,
        200 as ::core::ffi::c_int,
    );
    input_double(
        b"DosGauss.Width\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DosGauss_Width,
        0.2f64,
    );
    input_logical(
        b"FermiSurfer.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::fermisurfer_output,
        0 as ::core::ffi::c_int,
    );
    CGlobals::DosGauss_Width = CGlobals::DosGauss_Width / eV2Hartree;
    if CGlobals::Dos_fileout != 0 && CGlobals::DosGauss_fileout != 0 {
        'port_c_scope_25492: {
            if myid == Host_ID {
                'port_c_scope_25504: {
                    printf(
                        b"Dos.fileout and DosGauss.fileout are mutually exclusive.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::DosGauss_fileout != 0
        && (CGlobals::Solver != 3 as ::core::ffi::c_int
            && CGlobals::PeriodicGamma_flag != 1 as ::core::ffi::c_int)
    {
        'port_c_scope_25457: {
            if myid == Host_ID {
                'port_c_scope_25469: {
                    printf(
                        b"DosGauss.fileout is supported for only band calculation.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    r_vec[0 as ::core::ffi::c_int as usize] = -20.0f64;
    r_vec[1 as ::core::ffi::c_int as usize] = 20.0f64;
    input_doublev(
        b"Dos.Erange\0" as *const u8 as *const ::core::ffi::c_char,
        2 as ::core::ffi::c_int,
        &raw mut CGlobals::Dos_Erange as *mut ::core::ffi::c_double,
        &raw mut r_vec as *mut ::core::ffi::c_double,
    );
    CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize] =
        CGlobals::Dos_Erange[0 as ::core::ffi::c_int as usize] / eV2Hartree;
    CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize] =
        CGlobals::Dos_Erange[1 as ::core::ffi::c_int as usize] / eV2Hartree;
    i_vec[0 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid1;
    i_vec[1 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid2;
    i_vec[2 as ::core::ffi::c_int as usize] = CGlobals::Kspace_grid3;
    input_intv(
        b"Dos.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::Dos_Kgrid as *mut ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    input_logical(
        b"partial.charge\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::cal_partial_charge,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::cal_partial_charge != 0
        && (CGlobals::Dos_fileout == 0 as ::core::ffi::c_int
            && CGlobals::DosGauss_fileout == 0 as ::core::ffi::c_int)
    {
        'port_c_scope_25318: {
            if myid == Host_ID {
                'port_c_scope_25330: {
                    printf(
                        b"partial.charge can be switched on in case that\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                    printf(
                        b"either Dos.fileout or DosGauss.fileout is switched on.\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::cal_partial_charge != 0
        && (CGlobals::Solver != 2 as ::core::ffi::c_int
            && CGlobals::Solver != 3 as ::core::ffi::c_int)
    {
        'port_c_scope_25283: {
            if myid == Host_ID {
                'port_c_scope_25295: {
                    printf(
                        b"The calculation of partial charge is supported only for the Cluster and Band methods.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_double(
        b"partial.charge.energy.window\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::ene_win_partial_charge,
        0.0f64,
    );
    CGlobals::ene_win_partial_charge /= eV2Hartree;
    input_logical(
        b"COHP.calc.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::COHP_calc_flag,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"COHP.num.pairs\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::COHP_num_pairs,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::COHP_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_25135: {
            if CGlobals::Dos_fileout == 0 as ::core::ffi::c_int {
                'port_c_scope_25233: {
                    if myid == Host_ID {
                        printf(
                            b"In case of the COHP calculation, Dos.fileout should be switched on.\n\0"
                                as *const u8 as *const ::core::ffi::c_char,
                        );
                    }
                    po += 1;
                }
            }
            Allocate_Arrays(12 as ::core::ffi::c_int);
            fp = input_find(b"<COHP.pairs\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_25140: {
                    'port_c_scope_25141: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::COHP_num_pairs {
                            'port_c_scope_25167: {
                                fscanf(
                                    fp,
                                    b"%d %d %d %d %d %d\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    CGlobals::COHP_AtomA.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    CGlobals::COHP_AtomB.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    CGlobals::COHP_CellB1.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    CGlobals::COHP_CellB2.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                    CGlobals::COHP_CellB3.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"COHP.pairs>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_25144: {
                            if myid == Host_ID {
                                printf(
                                    b"Format error for COHP.pairs\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                );
                            }
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    input_logical(
        b"LNAO.calc.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LNAO_calc_flag,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"LNAO.num\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LNAO_num,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::LNAO_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_25028: {
            Allocate_Arrays(13 as ::core::ffi::c_int);
            fp = input_find(b"<LNAO.Atoms\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_25032: {
                    'port_c_scope_25033: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::LNAO_num {
                            'port_c_scope_25054: {
                                fscanf(
                                    fp,
                                    b"%d %d\0" as *const u8 as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    CGlobals::LNAO_Atoms.offset(i as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                                if i + 1 as ::core::ffi::c_int != j {
                                    'port_c_scope_25058: {
                                        printf(
                                            b"Format error for LNAO.Atoms. Check the serial number.\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        po += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"LNAO.Atoms>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_25036: {
                            printf(
                                b"Format error for LNAO.Atoms\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
        }
    }
    input_logical(
        b"LNBO.calc.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LNBO_calc_flag,
        0 as ::core::ffi::c_int,
    );
    input_int(
        b"LNBO.num\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::LNBO_num,
        1 as ::core::ffi::c_int,
    );
    if CGlobals::LNBO_calc_flag == 1 as ::core::ffi::c_int {
        'port_c_scope_24853: {
            Allocate_Arrays(14 as ::core::ffi::c_int);
            fp = input_find(b"<LNBO.Atoms\0" as *const u8 as *const ::core::ffi::c_char);
            if !fp.is_null() {
                'port_c_scope_24884: {
                    'port_c_scope_24885: {
                        i = 0 as ::core::ffi::c_int;
                        while i < CGlobals::LNBO_num {
                            'port_c_scope_24909: {
                                fscanf(
                                    fp,
                                    b"%d %d %d %d %d %d\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut j,
                                    (*CGlobals::LNBO_Atoms.offset(i as isize))
                                        .offset(0 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::LNBO_Atoms.offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::LNBO_Atoms.offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::LNBO_Atoms.offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                    (*CGlobals::LNBO_Atoms.offset(i as isize))
                                        .offset(4 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_int,
                                );
                                if i + 1 as ::core::ffi::c_int != j {
                                    'port_c_scope_24913: {
                                        printf(
                                            b"Format error for LNBO.Atoms. Check the serial number.\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                        );
                                        po += 1;
                                    }
                                }
                            }
                            i += 1;
                        }
                    }
                    if input_last(b"LNBO.Atoms>\0" as *const u8 as *const ::core::ffi::c_char) == 0
                    {
                        'port_c_scope_24888: {
                            printf(
                                b"Format error for LNBO.Atoms\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            po += 1;
                        }
                    }
                }
            }
            if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int {
                'port_c_scope_24858: {
                    if myid == Host_ID {
                        'port_c_scope_24870: {
                            printf(
                                b"LNBO is not supported for the non-collinear calculation.\n\0"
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
    }
    input_logical(
        b"HS.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::HS_fileout,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"Voronoi.charge\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Voronoi_Charge_flag,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"Voronoi.orbital.moment\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Voronoi_OrbM_flag,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"Wannier.Func.Calc\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Wannier_Func_Calc,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"Wannier90.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Wannier90_fileout,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::Wannier_Func_Calc != 0 {
        'port_c_scope_13133: {
            let mut tmp_Wannier_Pro_SelMat: *mut *mut ::core::ffi::c_int =
                ::core::ptr::null_mut::<*mut ::core::ffi::c_int>();
            let mut tmp_Wannier_Projector_Hybridize_Matrix: *mut *mut *mut ::core::ffi::c_double =
                ::core::ptr::null_mut::<*mut *mut ::core::ffi::c_double>();
            input_int(
                b"Wannier.Func.Num\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Func_Num,
                0 as ::core::ffi::c_int,
            );
            input_double(
                b"Wannier.Outer.Window.Bottom\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Outer_Window_Bottom,
                -10.0f64,
            );
            input_double(
                b"Wannier.Outer.Window.Top\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Outer_Window_Top,
                10.0f64,
            );
            input_double(
                b"Wannier.Inner.Window.Bottom\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Inner_Window_Bottom,
                0.0f64,
            );
            input_double(
                b"Wannier.Inner.Window.Top\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Inner_Window_Top,
                0.0f64,
            );
            input_double(
                b"CWF.disentangling.Erange.Bottom\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::CWF_disentangling_Erange_Bottom,
                -1000.0f64,
            );
            input_double(
                b"CWF.disentangling.Erange.Top\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::CWF_disentangling_Erange_Top,
                0.0f64,
            );
            input_double(
                b"CWF.disentangling.smearing.kBT0\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::CWF_disentangling_smearing_kBT0,
                0.3f64,
            );
            input_double(
                b"CWF.disentangling.smearing.kBT1\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::CWF_disentangling_smearing_kBT1,
                0.3f64,
            );
            input_double(
                b"CWF.disentangling.smearing.bound\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::CWF_disentangling_smearing_bound,
                1.0e-12f64,
            );
            input_logical(
                b"Wannier.Initial.Guess\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Initial_Guess,
                1 as ::core::ffi::c_int,
            );
            if CGlobals::Wannier_Outer_Window_Top - CGlobals::Wannier_Outer_Window_Bottom <= 0.0f64
            {
                'port_c_scope_24681: {
                    if myid == Host_ID {
                        'port_c_scope_24693: {
                            printf(
                                b"Error:WF  The top of the OUTER window should be higher than the bottom.\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if CGlobals::Wannier_Inner_Window_Top - CGlobals::Wannier_Inner_Window_Bottom < 0.0f64 {
                'port_c_scope_24650: {
                    if myid == Host_ID {
                        'port_c_scope_24662: {
                            printf(
                                b"Error:WF  The top of the INNER window should be higher than the bottom.\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if 0.0f64 < CGlobals::Wannier_Inner_Window_Top - CGlobals::Wannier_Inner_Window_Bottom {
                'port_c_scope_24599: {
                    if CGlobals::Wannier_Inner_Window_Bottom < CGlobals::Wannier_Outer_Window_Bottom
                        || CGlobals::Wannier_Inner_Window_Top > CGlobals::Wannier_Outer_Window_Top
                    {
                        'port_c_scope_24602: {
                            if myid == Host_ID {
                                'port_c_scope_24614: {
                                    printf(
                                        b"Error:WF  INNER window (%10.5f,%10.5f) is not inside of OUTER window (%10.5f,%10.5f).\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                        CGlobals::Wannier_Inner_Window_Bottom,
                                        CGlobals::Wannier_Inner_Window_Top,
                                        CGlobals::Wannier_Outer_Window_Bottom,
                                        CGlobals::Wannier_Outer_Window_Top,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            if fabs(CGlobals::Wannier_Inner_Window_Bottom - CGlobals::Wannier_Inner_Window_Top)
                < 1e-6f64
            {
                'port_c_scope_24563: {
                    if myid == Host_ID {
                        'port_c_scope_24571: {
                            printf(
                                b"Message:WF  The top and bottom of INNER window is the same.\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"Message:WF  We assume that you DO NOT want to use an inner window and no states will be frozen.\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    CGlobals::Wannier_Inner_Window_Top = CGlobals::Wannier_Inner_Window_Bottom;
                }
            }
            s_vec[0 as ::core::ffi::c_int as usize] =
                b"Ang\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[1 as ::core::ffi::c_int as usize] =
                b"AU\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            s_vec[2 as ::core::ffi::c_int as usize] =
                b"FRAC\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char;
            i_vec[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
            i_vec[2 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
            input_string2int(
                b"Wannier.Initial.Projectors.Unit\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_unit,
                3 as ::core::ffi::c_int,
                &raw mut s_vec as *mut *mut ::core::ffi::c_char,
                &raw mut i_vec as *mut ::core::ffi::c_int,
            );
            fp = input_find(
                b"<Wannier.Initial.Projectors\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_24362: {
                    'port_c_scope_24363: {
                        let mut po: ::core::ffi::c_int = 0;
                        let mut num_lines: ::core::ffi::c_int = 0;
                        let mut ctmp: [::core::ffi::c_char; 200] = [0; 200];
                        let mut tmp1: ::core::ffi::c_double = 0.;
                        let mut tmp2: ::core::ffi::c_double = 0.;
                        let mut tmp3: ::core::ffi::c_double = 0.;
                        let mut tmp4: ::core::ffi::c_double = 0.;
                        let mut tmp5: ::core::ffi::c_double = 0.;
                        let mut tmp6: ::core::ffi::c_double = 0.;
                        let mut tmp7: ::core::ffi::c_double = 0.;
                        let mut tmp8: ::core::ffi::c_double = 0.;
                        let mut tmp9: ::core::ffi::c_double = 0.;
                        po = 0 as ::core::ffi::c_int;
                        num_lines = 0 as ::core::ffi::c_int;
                        loop {
                            'port_c_scope_24411: {
                                fscanf(
                                    fp,
                                    b"%s %lf %lf %lf  %lf %lf %lf  %lf %lf %lf\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut ctmp as *mut ::core::ffi::c_char,
                                    &raw mut tmp1,
                                    &raw mut tmp2,
                                    &raw mut tmp3,
                                    &raw mut tmp4,
                                    &raw mut tmp5,
                                    &raw mut tmp6,
                                    &raw mut tmp7,
                                    &raw mut tmp8,
                                    &raw mut tmp9,
                                );
                                if strcmp(
                                    &raw mut ctmp as *mut ::core::ffi::c_char,
                                    b"Wannier.Initial.Projectors>\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                ) == 0 as ::core::ffi::c_int
                                {
                                    'port_c_scope_24425: {
                                        po = 1 as ::core::ffi::c_int;
                                    }
                                } else {
                                    'port_c_scope_24426: {
                                        num_lines += 1;
                                    }
                                }
                            }
                            if !(po == 0 as ::core::ffi::c_int
                                && num_lines < 10000 as ::core::ffi::c_int)
                            {
                                break;
                            }
                        }
                        if strcmp(
                            &raw mut ctmp as *mut ::core::ffi::c_char,
                            b"Wannier.Initial.Projectors>\0" as *const u8
                                as *const ::core::ffi::c_char,
                        ) != 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_24378: {
                                if myid == Host_ID {
                                    'port_c_scope_24390: {
                                        printf(
                                            b"Format error for Wannier.Initial.Projectors\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                MPI_Finalize();
                                exit(0 as ::core::ffi::c_int);
                            }
                        }
                        CGlobals::Wannier_Num_Kinds_Projectors = num_lines;
                    }
                }
            }
            MPI_Barrier(CGlobals::mpi_comm_level1);
            Allocate_Arrays(8 as ::core::ffi::c_int);
            tmp_Wannier_Pro_SelMat = malloc(
                (::core::mem::size_of::<*mut ::core::ffi::c_int>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            ) as *mut *mut ::core::ffi::c_int;
            'port_c_scope_13162: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_24291: {
                        let fresh21 = &raw mut *tmp_Wannier_Pro_SelMat.offset(i as isize);
                        *fresh21 = malloc(
                            (::core::mem::size_of::<::core::ffi::c_int>() as size_t)
                                .wrapping_mul(Max_Num_WF_Projs as size_t),
                        ) as *mut ::core::ffi::c_int;
                        'port_c_scope_24293: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Max_Num_WF_Projs {
                                'port_c_scope_24297: {
                                    *(*tmp_Wannier_Pro_SelMat.offset(i as isize))
                                        .offset(j as isize) = -(1 as ::core::ffi::c_int);
                                }
                                j += 1;
                            }
                        }
                    }
                    i += 1;
                }
            }
            tmp_Wannier_Projector_Hybridize_Matrix = malloc(
                (::core::mem::size_of::<*mut *mut ::core::ffi::c_double>() as size_t)
                    .wrapping_mul(CGlobals::Wannier_Num_Kinds_Projectors as size_t),
            )
                as *mut *mut *mut ::core::ffi::c_double;
            'port_c_scope_13164: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_24221: {
                        let fresh22 =
                            &raw mut *tmp_Wannier_Projector_Hybridize_Matrix.offset(i as isize);
                        *fresh22 = malloc(
                            (::core::mem::size_of::<*mut ::core::ffi::c_double>() as size_t)
                                .wrapping_mul(Max_Num_WF_Projs as size_t),
                        ) as *mut *mut ::core::ffi::c_double;
                        'port_c_scope_24223: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Max_Num_WF_Projs {
                                'port_c_scope_24227: {
                                    let fresh23 =
                                        &raw mut *(*tmp_Wannier_Projector_Hybridize_Matrix
                                            .offset(i as isize))
                                        .offset(j as isize);
                                    *fresh23 = malloc(
                                        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                                            .wrapping_mul(Max_Num_WF_Projs as size_t),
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
            num_wannier_total_projectors = 0 as ::core::ffi::c_int;
            fp = input_find(
                b"<Wannier.Initial.Projectors\0" as *const u8 as *const ::core::ffi::c_char,
            );
            if !fp.is_null() {
                'port_c_scope_13941: {
                    'port_c_scope_13942: {
                        let mut ctmp: [::core::ffi::c_char; 500] = [0; 500];
                        'port_c_scope_13944: {
                            i = 0 as ::core::ffi::c_int;
                            while i < CGlobals::Wannier_Num_Kinds_Projectors {
                                'port_c_scope_13948: {
                                    fscanf(
                                        fp,
                                        b"%s %lf %lf %lf  %lf %lf %lf  %lf %lf %lf\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut ctmp as *mut ::core::ffi::c_char,
                                        (*CGlobals::Wannier_Pos.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_Pos.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_Pos.offset(i as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_Z_Direction.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_Z_Direction.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_Z_Direction.offset(i as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_X_Direction.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_X_Direction.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_X_Direction.offset(i as isize))
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    );
                                    num_wannier_total_projectors += Analyze_Wannier_Projectors(
                                        i,
                                        &raw mut ctmp as *mut ::core::ffi::c_char,
                                        tmp_Wannier_Pro_SelMat,
                                        tmp_Wannier_Projector_Hybridize_Matrix,
                                    );
                                    if CGlobals::Wannier_unit == 2 as ::core::ffi::c_int {
                                        'port_c_scope_19576: {
                                            'port_c_scope_19577: {
                                                k = 1 as ::core::ffi::c_int;
                                                while k <= 3 as ::core::ffi::c_int {
                                                    'port_c_scope_19797: {
                                                        if 2 as ::core::ffi::c_int
                                                            <= CGlobals::level_stdout
                                                        {
                                                            printf(
                                                                b" %10.5f -> \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*CGlobals::Wannier_Pos
                                                                    .offset(i as isize))
                                                                .offset(k as isize),
                                                            );
                                                        }
                                                        itmp = *(*CGlobals::Wannier_Pos
                                                            .offset(i as isize))
                                                        .offset(k as isize)
                                                            as ::core::ffi::c_int;
                                                        if 1.0f64
                                                            < *(*CGlobals::Wannier_Pos
                                                                .offset(i as isize))
                                                            .offset(k as isize)
                                                        {
                                                            'port_c_scope_19823: {
                                                                *(*CGlobals::Wannier_Pos.offset(i as isize)).offset(k as isize) = *(*CGlobals::Wannier_Pos
                                                                    .offset(i as isize))
                                                                    .offset(k as isize) - itmp as ::core::ffi::c_double;
                                                            }
                                                        } else if *(*CGlobals::Wannier_Pos
                                                            .offset(i as isize))
                                                        .offset(k as isize)
                                                            < 0.0f64
                                                        {
                                                            'port_c_scope_19826: {
                                                                *(*CGlobals::Wannier_Pos.offset(i as isize)).offset(k as isize) = *(*CGlobals::Wannier_Pos
                                                                    .offset(i as isize))
                                                                    .offset(k as isize)
                                                                    + (abs(itmp) + 1 as ::core::ffi::c_int)
                                                                        as ::core::ffi::c_double;
                                                            }
                                                        }
                                                        if 2 as ::core::ffi::c_int
                                                            <= CGlobals::level_stdout
                                                        {
                                                            printf(
                                                                b" %10.5f  \0" as *const u8
                                                                    as *const ::core::ffi::c_char,
                                                                *(*CGlobals::Wannier_Pos
                                                                    .offset(i as isize))
                                                                .offset(k as isize),
                                                            );
                                                        }
                                                    }
                                                    k += 1;
                                                }
                                            }
                                            x = *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                    [1 as ::core::ffi::c_int as usize]
                                                + *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    * CGlobals::tv
                                                        [2 as ::core::ffi::c_int as usize]
                                                        [1 as ::core::ffi::c_int as usize]
                                                + *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    * CGlobals::tv
                                                        [3 as ::core::ffi::c_int as usize]
                                                        [1 as ::core::ffi::c_int as usize];
                                            y = *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                    [2 as ::core::ffi::c_int as usize]
                                                + *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    * CGlobals::tv
                                                        [2 as ::core::ffi::c_int as usize]
                                                        [2 as ::core::ffi::c_int as usize]
                                                + *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    * CGlobals::tv
                                                        [3 as ::core::ffi::c_int as usize]
                                                        [2 as ::core::ffi::c_int as usize];
                                            z = *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize)
                                                * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                                                    [3 as ::core::ffi::c_int as usize]
                                                + *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    * CGlobals::tv
                                                        [2 as ::core::ffi::c_int as usize]
                                                        [3 as ::core::ffi::c_int as usize]
                                                + *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    * CGlobals::tv
                                                        [3 as ::core::ffi::c_int as usize]
                                                        [3 as ::core::ffi::c_int as usize];
                                            *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) = x;
                                            *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) = y;
                                            *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(3 as ::core::ffi::c_int as isize) = z;
                                        }
                                    }
                                    if CGlobals::Wannier_unit == 0 as ::core::ffi::c_int {
                                        'port_c_scope_19508: {
                                            *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(1 as ::core::ffi::c_int as isize) =
                                                *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize)
                                                    / BohrR;
                                            *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(2 as ::core::ffi::c_int as isize) =
                                                *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize)
                                                    / BohrR;
                                            *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                .offset(3 as ::core::ffi::c_int as isize) =
                                                *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize)
                                                    / BohrR;
                                        }
                                    }
                                    if myid == Host_ID {
                                        'port_c_scope_19463: {
                                            printf(
                                                b"Projector Center(Ang.): (%10.5f, %10.5f, %10.5f)\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(1 as ::core::ffi::c_int as isize) * BohrR,
                                                *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(2 as ::core::ffi::c_int as isize) * BohrR,
                                                *(*CGlobals::Wannier_Pos.offset(i as isize))
                                                    .offset(3 as ::core::ffi::c_int as isize) * BohrR,
                                            );
                                        }
                                    }
                                    Get_Euler_Rotation_Angle(
                                        *(*CGlobals::Wannier_Z_Direction.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Wannier_Z_Direction.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Wannier_Z_Direction.offset(i as isize))
                                            .offset(3 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Wannier_X_Direction.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Wannier_X_Direction.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize),
                                        *(*CGlobals::Wannier_X_Direction.offset(i as isize))
                                            .offset(3 as ::core::ffi::c_int as isize),
                                        (*CGlobals::Wannier_Euler_Rotation_Angle.offset(i as isize))
                                            .offset(0 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_Euler_Rotation_Angle.offset(i as isize))
                                            .offset(1 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                        (*CGlobals::Wannier_Euler_Rotation_Angle.offset(i as isize))
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    );
                                    'port_c_scope_13955: {
                                        k = 1 as ::core::ffi::c_int;
                                        while k <= 3 as ::core::ffi::c_int {
                                            'port_c_scope_13959: {
                                                let mut tmpRotMat: [[::core::ffi::c_double; 7]; 7] =
                                                    [[0.; 7]; 7];
                                                let mut jmp: ::core::ffi::c_int = 0;
                                                let mut jm: ::core::ffi::c_int = 0;
                                                if *(*CGlobals::Wannier_NumL_Pro.offset(i as isize))
                                                    .offset(k as isize)
                                                    != 0 as ::core::ffi::c_int
                                                {
                                                    'port_c_scope_13964: {
                                                        Get_Rotational_Matrix(
                                                            *(*CGlobals::Wannier_Euler_Rotation_Angle
                                                                .offset(i as isize))
                                                            .offset(
                                                                0 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*CGlobals::Wannier_Euler_Rotation_Angle
                                                                .offset(i as isize))
                                                            .offset(
                                                                1 as ::core::ffi::c_int as isize,
                                                            ),
                                                            *(*CGlobals::Wannier_Euler_Rotation_Angle
                                                                .offset(i as isize))
                                                            .offset(
                                                                2 as ::core::ffi::c_int as isize,
                                                            ),
                                                            k,
                                                            &raw mut tmpRotMat
                                                                as *mut [::core::ffi::c_double; 7],
                                                        );
                                                        'port_c_scope_13966: {
                                                            jmp = 0 as ::core::ffi::c_int;
                                                            while jmp
                                                                < 2 as ::core::ffi::c_int * k
                                                                    + 1 as ::core::ffi::c_int
                                                            {
                                                                'port_c_scope_13970: {
                                                                    'port_c_scope_13971: {
                                                                        jm =
                                                                            0 as ::core::ffi::c_int;
                                                                        while jm
                                                                            < 2 as ::core::ffi::c_int * k + 1 as ::core::ffi::c_int
                                                                        {
                                                                            'port_c_scope_13975: {
                                                                                *(*(*(*CGlobals::Wannier_RotMat_for_Real_Func.offset(i as isize))
                                                                                    .offset(k as isize))
                                                                                    .offset(jmp as isize))
                                                                                    .offset(jm as isize) = tmpRotMat[jmp as usize][jm as usize];
                                                                            }
                                                                            jm += 1;
                                                                        }
                                                                    }
                                                                }
                                                                jmp += 1;
                                                            }
                                                        }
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
            }
            if num_wannier_total_projectors != CGlobals::Wannier_Func_Num
                && CGlobals::Wannier_Initial_Guess == 1 as ::core::ffi::c_int
            {
                'port_c_scope_13903: {
                    if myid == Host_ID {
                        'port_c_scope_13915: {
                            printf(
                                b"Error:WF  The number (%d) of projectors is not same as that (%d) of Wannier functions\n\0"
                                    as *const u8 as *const ::core::ffi::c_char,
                                num_wannier_total_projectors,
                                CGlobals::Wannier_Func_Num,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            'port_c_scope_13168: {
                Allocate_Arrays(9 as ::core::ffi::c_int);
                j = 0 as ::core::ffi::c_int;
                'port_c_scope_13703: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Wannier_Num_Kinds_Projectors {
                        'port_c_scope_13707: {
                            'port_c_scope_13708: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *CGlobals::Wannier_Num_Pro.offset(i as isize) {
                                    'port_c_scope_13853: {
                                        *(*CGlobals::Wannier_Select_Matrix.offset(i as isize))
                                            .offset(k as isize) = *(*tmp_Wannier_Pro_SelMat
                                            .offset(i as isize))
                                        .offset(k as isize);
                                    }
                                    k += 1;
                                }
                            }
                            'port_c_scope_13709: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *CGlobals::Wannier_Num_Pro.offset(i as isize) {
                                    'port_c_scope_13790: {
                                        'port_c_scope_13791: {
                                            l = 0 as ::core::ffi::c_int;
                                            while l < *CGlobals::Wannier_Num_Pro.offset(i as isize)
                                            {
                                                'port_c_scope_13795: {
                                                    *(*(*CGlobals::Wannier_Projector_Hybridize_Matrix.offset(i as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize) = *(*(*tmp_Wannier_Projector_Hybridize_Matrix
                                                        .offset(i as isize))
                                                        .offset(k as isize))
                                                        .offset(l as isize);
                                                }
                                                l += 1;
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            'port_c_scope_13710: {
                                k = 0 as ::core::ffi::c_int;
                                while k < *CGlobals::Wannier_Num_Pro.offset(i as isize) {
                                    'port_c_scope_13714: {
                                        *(*CGlobals::Wannier_Guide
                                            .offset(0 as ::core::ffi::c_int as isize))
                                        .offset(j as isize) = *(*CGlobals::Wannier_Pos
                                            .offset(i as isize))
                                        .offset(1 as ::core::ffi::c_int as isize);
                                        *(*CGlobals::Wannier_Guide
                                            .offset(1 as ::core::ffi::c_int as isize))
                                        .offset(j as isize) = *(*CGlobals::Wannier_Pos
                                            .offset(i as isize))
                                        .offset(2 as ::core::ffi::c_int as isize);
                                        *(*CGlobals::Wannier_Guide
                                            .offset(2 as ::core::ffi::c_int as isize))
                                        .offset(j as isize) = *(*CGlobals::Wannier_Pos
                                            .offset(i as isize))
                                        .offset(3 as ::core::ffi::c_int as isize);
                                        j += 1;
                                    }
                                    k += 1;
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            i_vec2[0 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
            i_vec2[1 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
            i_vec2[2 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
            input_intv(
                b"Wannier.Kgrid\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
                &raw mut i_vec as *mut ::core::ffi::c_int,
                &raw mut i_vec2 as *mut ::core::ffi::c_int,
            );
            CGlobals::Wannier_grid1 = i_vec[0 as ::core::ffi::c_int as usize];
            CGlobals::Wannier_grid2 = i_vec[1 as ::core::ffi::c_int as usize];
            CGlobals::Wannier_grid3 = i_vec[2 as ::core::ffi::c_int as usize];
            input_int(
                b"Wannier.MaxShells\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_MaxShells,
                12 as ::core::ffi::c_int,
            );
            input_int(
                b"Wannier.Minimizing.Max.Steps\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Minimizing_Max_Steps,
                200 as ::core::ffi::c_int,
            );
            input_logical(
                b"Wannier.Interpolated.Bands\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Draw_Int_Bands,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::Wannier_Draw_Int_Bands != 0 {
                'port_c_scope_13598: {
                    if CGlobals::Band_disp_switch == 0 {
                        'port_c_scope_13601: {
                            if myid == Host_ID {
                                'port_c_scope_13613: {
                                    printf(
                                        b"Error:WF You are requiring for plotting the interpolated bands but without turn on key word Band.dispersion.\n\0"
                                            as *const u8 as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            input_logical(
                b"Wannier.Function.Plot\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Draw_MLWF,
                0 as ::core::ffi::c_int,
            );
            i_vec2[0 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec2[1 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            i_vec2[2 as ::core::ffi::c_int as usize] = 0 as ::core::ffi::c_int;
            input_intv(
                b"Wannier.Function.Plot.SuperCells\0" as *const u8 as *const ::core::ffi::c_char,
                3 as ::core::ffi::c_int,
                &raw mut CGlobals::Wannier_Plot_SuperCells as *mut ::core::ffi::c_int,
                &raw mut i_vec2 as *mut ::core::ffi::c_int,
            );
            if CGlobals::Wannier_grid1
                < 2 as ::core::ffi::c_int
                    * CGlobals::Wannier_Plot_SuperCells[0 as ::core::ffi::c_int as usize]
                    + 1 as ::core::ffi::c_int
                || CGlobals::Wannier_grid2
                    < 2 as ::core::ffi::c_int
                        * CGlobals::Wannier_Plot_SuperCells[1 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int
                || CGlobals::Wannier_grid3
                    < 2 as ::core::ffi::c_int
                        * CGlobals::Wannier_Plot_SuperCells[2 as ::core::ffi::c_int as usize]
                        + 1 as ::core::ffi::c_int
            {
                'port_c_scope_13490: {
                    if myid == Host_ID {
                        'port_c_scope_13502: {
                            printf(
                                b"Error:WF, the following condition should be satisfied\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                            printf(
                                b"    (2*Wannier.Function.Plot.SuperCells+1)<=Wannier.Kgrid\n\0"
                                    as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            input_double(
                b"Wannier.Dis.Mixing.Para\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Dis_Mixing_Para,
                0.5f64,
            );
            input_double(
                b"Wannier.Dis.Conv.Criterion\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Dis_Conv_Criterion,
                1e-8f64,
            );
            input_int(
                b"Wannier.Dis.SCF.Max.Steps\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Dis_SCF_Max_Steps,
                200 as ::core::ffi::c_int,
            );
            input_int(
                b"Wannier.Minimizing.Scheme\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Min_Scheme,
                0 as ::core::ffi::c_int,
            );
            input_double(
                b"Wannier.Minimizing.StepLength\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Min_StepLength,
                2.0f64,
            );
            input_int(
                b"Wannier.Minimizing.Secant.Steps\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Min_Secant_Steps,
                5 as ::core::ffi::c_int,
            );
            input_double(
                b"Wannier.Minimizing.Secant.StepLength\0" as *const u8
                    as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Min_Secant_StepLength,
                2.0f64,
            );
            input_double(
                b"Wannier.Minimizing.Conv.Criterion\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Min_Conv_Criterion,
                1e-8f64,
            );
            input_logical(
                b"Wannier.Output.kmesh\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Output_kmesh,
                0 as ::core::ffi::c_int,
            );
            input_logical(
                b"Wannier.Readin.Overlap.Matrix\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Wannier_Readin_Overlap_Matrix,
                0 as ::core::ffi::c_int,
            );
            if CGlobals::Wannier_Readin_Overlap_Matrix == 1 as ::core::ffi::c_int {
                'port_c_scope_13330: {
                    sprintf(
                        &raw mut file_check as *mut ::core::ffi::c_char,
                        b"%s%s.mmn\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::filename as *mut ::core::ffi::c_char,
                    );
                    fp_check = fopen(
                        &raw mut file_check as *mut ::core::ffi::c_char,
                        b"r\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp_check.is_null() {
                        'port_c_scope_13334: {
                            fclose(fp_check);
                        }
                    } else {
                        'port_c_scope_13335: {
                            if myid == Host_ID {
                                'port_c_scope_13347: {
                                    printf(
                                        b"\nError:WF  not found %s\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut file_check as *mut ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            }
            if CGlobals::Wannier_Readin_Overlap_Matrix == 0 as ::core::ffi::c_int {
                CGlobals::Wannier_Output_Overlap_Matrix = 1 as ::core::ffi::c_int;
            } else {
                CGlobals::Wannier_Output_Overlap_Matrix = 0 as ::core::ffi::c_int;
            }
            CGlobals::Wannier_Readin_Projection_Matrix = 0 as ::core::ffi::c_int;
            if CGlobals::Wannier_Initial_Guess == 1 as ::core::ffi::c_int {
                CGlobals::Wannier_Output_Projection_Matrix = 1 as ::core::ffi::c_int;
            } else {
                CGlobals::Wannier_Output_Projection_Matrix = 0 as ::core::ffi::c_int;
            }
            if CGlobals::Wannier_Readin_Overlap_Matrix == 1 as ::core::ffi::c_int {
                CGlobals::DFTSCF_loop = 1 as ::core::ffi::c_int;
            }
            'port_c_scope_13201: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13274: {
                        free(*tmp_Wannier_Pro_SelMat.offset(i as isize) as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_Wannier_Pro_SelMat as *mut ::core::ffi::c_void);
            'port_c_scope_13203: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::Wannier_Num_Kinds_Projectors {
                    'port_c_scope_13216: {
                        'port_c_scope_13217: {
                            j = 0 as ::core::ffi::c_int;
                            while j < Max_Num_WF_Projs {
                                'port_c_scope_13232: {
                                    free(
                                        *(*tmp_Wannier_Projector_Hybridize_Matrix
                                            .offset(i as isize))
                                        .offset(j as isize)
                                            as *mut ::core::ffi::c_void,
                                    );
                                }
                                j += 1;
                            }
                        }
                        free(*tmp_Wannier_Projector_Hybridize_Matrix.offset(i as isize)
                            as *mut ::core::ffi::c_void);
                    }
                    i += 1;
                }
            }
            free(tmp_Wannier_Projector_Hybridize_Matrix as *mut ::core::ffi::c_void);
        }
    }
    input_logical(
        b"scf.stress.tensor\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::scf_stress_flag,
        0 as ::core::ffi::c_int,
    );
    input_double(
        b"MD.applied.pressure\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::MD_applied_pressure,
        0.0f64,
    );
    i_vec[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    i_vec[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    input_intv(
        b"MD.applied.pressure.flag\0" as *const u8 as *const ::core::ffi::c_char,
        3 as ::core::ffi::c_int,
        &raw mut CGlobals::MD_applied_pressure_flag as *mut ::core::ffi::c_int,
        &raw mut i_vec as *mut ::core::ffi::c_int,
    );
    CGlobals::MD_cellopt_flag = 0 as ::core::ffi::c_int;
    if CGlobals::MD_switch == 17 as ::core::ffi::c_int
        || CGlobals::MD_switch == 18 as ::core::ffi::c_int
    {
        'port_c_scope_13056: {
            CGlobals::scf_stress_flag = 1 as ::core::ffi::c_int;
            CGlobals::MD_cellopt_flag = 1 as ::core::ffi::c_int;
        }
    }
    if CGlobals::MD_switch == 27 as ::core::ffi::c_int
        || CGlobals::MD_switch == 28 as ::core::ffi::c_int
        || CGlobals::MD_switch == 29 as ::core::ffi::c_int
        || CGlobals::MD_switch == 30 as ::core::ffi::c_int
    {
        'port_c_scope_13028: {
            CGlobals::scf_stress_flag = 1 as ::core::ffi::c_int;
            CGlobals::MD_cellopt_flag = 1 as ::core::ffi::c_int;
        }
    }
    if CGlobals::scf_stress_flag == 1 as ::core::ffi::c_int
        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
    {
        'port_c_scope_12996: {
            if myid == Host_ID {
                'port_c_scope_13008: {
                    printf(
                        b"Orbital optimization is not compatible with stress calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::scf_stress_flag == 1 as ::core::ffi::c_int
        && CGlobals::Hub_U_switch == 1 as ::core::ffi::c_int
        && CGlobals::Hub_U_occupation == 1 as ::core::ffi::c_int
    {
        'port_c_scope_12959: {
            if myid == Host_ID {
                'port_c_scope_12971: {
                    printf(
                        b"\n 'full' local propjector in DFT+U is not compatible with stress calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::scf_stress_flag == 1 as ::core::ffi::c_int
        && CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
    {
        'port_c_scope_12927: {
            if myid == Host_ID {
                'port_c_scope_12939: {
                    printf(
                        b"\n Non-collinear calculation is not compatible with stress calculation.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    input_logical(
        b"Population.Analysis.AO.Wanniers\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::pop_anal_aow_flag,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"XANES.gs.fileout\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::xanes_gs_fileout,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"XANES.calc\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::xanes_calc,
        0 as ::core::ffi::c_int,
    );
    input_string(
        b"XANES.gs.file\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::xanes_gs_file as *mut ::core::ffi::c_char,
        b"default\0" as *const u8 as *const ::core::ffi::c_char,
    );
    input_double(
        b"XANES.energy.range\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::xanes_energy_range,
        8.0f64,
    );
    CGlobals::xanes_energy_range = CGlobals::xanes_energy_range / eV2Hartree;
    if CGlobals::xanes_calc == 1 as ::core::ffi::c_int {
        'port_c_scope_12689: {
            let mut operate: [::core::ffi::c_char; 500] = [0; 500];
            if CGlobals::SpinP_switch == 0 as ::core::ffi::c_int {
                'port_c_scope_12837: {
                    if myid == Host_ID {
                        'port_c_scope_12849: {
                            printf(
                                b"scf.SpinPolarization should be ON or NC\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
            if strcmp(
                b"default\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::xanes_gs_file as *mut ::core::ffi::c_char,
            ) != 0 as ::core::ffi::c_int
            {
                'port_c_scope_12694: {
                    sprintf(
                        &raw mut operate as *mut ::core::ffi::c_char,
                        b"%s%s\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                        &raw mut CGlobals::xanes_gs_file as *mut ::core::ffi::c_char,
                    );
                    fp1 = fopen(
                        &raw mut operate as *mut ::core::ffi::c_char,
                        b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                    ) as *mut FILE;
                    if !fp1.is_null() {
                        'port_c_scope_12721: {
                            fread(
                                &raw mut i as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                1 as size_t,
                                fp1,
                            );
                            fread(
                                &raw mut j as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                1 as size_t,
                                fp1,
                            );
                            fread(
                                &raw mut CGlobals::HOMO_XANES as *mut ::core::ffi::c_int
                                    as *mut ::core::ffi::c_void,
                                ::core::mem::size_of::<::core::ffi::c_int>() as size_t,
                                2 as size_t,
                                fp1,
                            );
                            fclose(fp1);
                        }
                    } else {
                        'port_c_scope_12722: {
                            if myid == Host_ID {
                                'port_c_scope_12734: {
                                    printf(
                                        b"Cannot open %s\n\0" as *const u8
                                            as *const ::core::ffi::c_char,
                                        &raw mut CGlobals::xanes_gs_file
                                            as *mut ::core::ffi::c_char,
                                    );
                                }
                            }
                            MPI_Finalize();
                            exit(0 as ::core::ffi::c_int);
                        }
                    }
                }
            } else {
                'port_c_scope_12695: {
                    if myid == Host_ID {
                        'port_c_scope_12707: {
                            printf(
                                b"Please speficiy a file by xanes.gs.fileout\n\0" as *const u8
                                    as *const ::core::ffi::c_char,
                            );
                        }
                    }
                    MPI_Finalize();
                    exit(0 as ::core::ffi::c_int);
                }
            }
        }
    }
    if CGlobals::SpinP_switch == 3 as ::core::ffi::c_int
        && CGlobals::xanes_calc == 1 as ::core::ffi::c_int
    {
        CGlobals::xmcd_calc = 1 as ::core::ffi::c_int;
    }
    input_logical(
        b"XMCD.calc\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::xmcd_calc,
        0 as ::core::ffi::c_int,
    );
    if CGlobals::XC_switch == 5 as ::core::ffi::c_int {
        'port_c_scope_12604: {
            input_double(
                b"scf.xmin.Rec.Coulomb\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::xmin_Rec_Coulomb,
                -14.0f64,
            );
            input_double(
                b"scf.xmax.Rec.Coulomb\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::xmax_Rec_Coulomb,
                14.0f64,
            );
            input_int(
                b"scf.Ng1.Rec.Coulomb\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Ng1_Rec_Coulomb,
                11 as ::core::ffi::c_int,
            );
            input_int(
                b"scf.Nrank.Rec.Coulomb\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut CGlobals::Nrank_Rec_Coulomb,
                900 as ::core::ffi::c_int,
            );
            Allocate_Arrays(15 as ::core::ffi::c_int);
        }
    }
    input_logical(
        b"scf.Polarization.ABC\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Polarization_ABC_flag,
        0 as ::core::ffi::c_int,
    );
    input_logical(
        b"calc.ABC.flag\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::Calc_ABC_flag,
        0 as ::core::ffi::c_int,
    );
    input_close();
    if po > 0 as ::core::ffi::c_int || input_errorCount() > 0 as ::core::ffi::c_int {
        'port_c_scope_12540: {
            printf(b"errors in the inputfile\n\0" as *const u8 as *const ::core::ffi::c_char);
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    if CGlobals::Solver != 4 as ::core::ffi::c_int
        && CGlobals::GeoOpt_RestartFromFile != 1 as ::core::ffi::c_int
    {
        Set_In_First_Cell();
    }
    k = 0 as ::core::ffi::c_int;
    'port_c_scope_11463: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_11561: {
                *(*CGlobals::His_Gxyz.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k as isize) =
                    *(*CGlobals::Gxyz.offset(i as isize)).offset(1 as ::core::ffi::c_int as isize);
                k += 1;
                *(*CGlobals::His_Gxyz.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k as isize) =
                    *(*CGlobals::Gxyz.offset(i as isize)).offset(2 as ::core::ffi::c_int as isize);
                k += 1;
                *(*CGlobals::His_Gxyz.offset(0 as ::core::ffi::c_int as isize))
                    .offset(k as isize) =
                    *(*CGlobals::Gxyz.offset(i as isize)).offset(3 as ::core::ffi::c_int as isize);
                k += 1;
            }
            i += 1;
        }
    }
    if CGlobals::Solver == 3 as ::core::ffi::c_int
        && CGlobals::way_of_kpoint == 2 as ::core::ffi::c_int
    {
        'port_c_scope_11503: {
            Generating_MP_Special_Kpt(
                CGlobals::atomnum,
                CGlobals::SpeciesNum,
                &raw mut CGlobals::tv as *mut [::core::ffi::c_double; 4],
                CGlobals::Gxyz,
                CGlobals::InitN_USpin,
                CGlobals::InitN_DSpin,
                CGlobals::Criterion_MP_Special_Kpt,
                CGlobals::SpinP_switch,
                CGlobals::WhatSpecies,
                CGlobals::Kspace_grid1,
                CGlobals::Kspace_grid2,
                CGlobals::Kspace_grid3,
            );
        }
    }
    if myid == Host_ID
        && CGlobals::MYID_MPI_COMM_WORLD == Host_ID
        && (0 as ::core::ffi::c_int) < CGlobals::level_stdout
    {
        'port_c_scope_11467: {
            printf(
                b"\n\n<Input_std>  Your input file was normally read.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            printf(
                b"<Input_std>  The system includes %i species and %i atoms.\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                CGlobals::real_SpeciesNum,
                CGlobals::atomnum,
            );
        }
    }
}
unsafe extern "C" fn Remake_RestartFile(
    mut numprocs_new: ::core::ffi::c_int,
    mut numprocs_old: ::core::ffi::c_int,
    mut N1: ::core::ffi::c_int,
    mut N2: ::core::ffi::c_int,
    mut N3: ::core::ffi::c_int,
    mut SpinFlag_old: ::core::ffi::c_int,
) {
    let mut myid: ::core::ffi::c_int = 0;
    let mut ID: ::core::ffi::c_int = 0;
    let mut N2D: ::core::ffi::c_int = 0;
    let mut n2Ds_new: ::core::ffi::c_int = 0;
    let mut n2De_new: ::core::ffi::c_int = 0;
    let mut n2Ds_old: ::core::ffi::c_int = 0;
    let mut n2De_old: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut spin: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut n3: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut IDs_old: ::core::ffi::c_int = 0;
    let mut IDe_old: ::core::ffi::c_int = 0;
    let mut n2D: ::core::ffi::c_int = 0;
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fp2: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut fileCD1: [::core::ffi::c_char; 500] = [0; 500];
    let mut fileCD2: [::core::ffi::c_char; 500] = [0; 500];
    let mut file_check: [::core::ffi::c_char; 500] = [0; 500];
    let mut tmp_array0: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut tmp_array1: *mut ::core::ffi::c_double =
        ::core::ptr::null_mut::<::core::ffi::c_double>();
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    N2D = N1 * N2;
    n2Ds_new = (myid * N2D + numprocs_new - 1 as ::core::ffi::c_int) / numprocs_new;
    n2De_new = ((myid + 1 as ::core::ffi::c_int) * N2D + numprocs_new - 1 as ::core::ffi::c_int)
        / numprocs_new;
    IDs_old = n2Ds_new * numprocs_old / N2D;
    IDe_old = n2De_new * numprocs_old / N2D;
    num = (n2De_new - n2Ds_new) * N3;
    tmp_array1 = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t).wrapping_mul(num as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_32807: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_33517: {
                'port_c_scope_33518: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Extrapolated_Charge_History {
                        'port_c_scope_33522: {
                            n = 0 as ::core::ffi::c_int;
                            'port_c_scope_33524: {
                                ID = IDs_old;
                                while ID <= IDe_old {
                                    'port_c_scope_33625: {
                                        n2Ds_old = (ID * N2D + numprocs_old
                                            - 1 as ::core::ffi::c_int)
                                            / numprocs_old;
                                        n2De_old = ((ID + 1 as ::core::ffi::c_int) * N2D
                                            + numprocs_old
                                            - 1 as ::core::ffi::c_int)
                                            / numprocs_old;
                                        num = (n2De_old - n2Ds_old) * N3;
                                        tmp_array0 = malloc(
                                            (::core::mem::size_of::<::core::ffi::c_double>()
                                                as size_t)
                                                .wrapping_mul(num as size_t),
                                        )
                                            as *mut ::core::ffi::c_double;
                                        sprintf(
                                            &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                            b"%s%s_rst/%s.crst%i_%i_%i\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                            &raw mut CGlobals::restart_filename
                                                as *mut ::core::ffi::c_char,
                                            &raw mut CGlobals::restart_filename
                                                as *mut ::core::ffi::c_char,
                                            spin,
                                            ID,
                                            i,
                                        );
                                        fp = fopen(
                                            &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                            b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                                        ) as *mut FILE;
                                        if !fp.is_null() {
                                            'port_c_scope_33640: {
                                                fread(
                                                    tmp_array0 as *mut ::core::ffi::c_void,
                                                    ::core::mem::size_of::<::core::ffi::c_double>()
                                                        as size_t,
                                                    num as size_t,
                                                    fp,
                                                );
                                                fclose(fp);
                                                'port_c_scope_33643: {
                                                    n2D = n2Ds_old;
                                                    while n2D < n2De_old {
                                                        'port_c_scope_33647: {
                                                            if n2Ds_new <= n2D && n2D < n2De_new {
                                                                'port_c_scope_33650: {
                                                                    'port_c_scope_33651: {
                                                                        n3 =
                                                                            0 as ::core::ffi::c_int;
                                                                        while n3 < N3 {
                                                                            'port_c_scope_33655: {
                                                                                m = (n2D
                                                                                    - n2Ds_old)
                                                                                    * N3
                                                                                    + n3;
                                                                                *tmp_array1
                                                                                    .offset(
                                                                                        n as isize,
                                                                                    ) = *tmp_array0
                                                                                    .offset(
                                                                                        m as isize,
                                                                                    );
                                                                                n += 1;
                                                                            }
                                                                            n3 += 1;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        n2D += 1;
                                                    }
                                                }
                                            }
                                        }
                                        free(tmp_array0 as *mut ::core::ffi::c_void);
                                    }
                                    ID += 1;
                                }
                            }
                            sprintf(
                                &raw mut fileCD2 as *mut ::core::ffi::c_char,
                                b"%s%s_rst/%s.crst%i_%i_%i_tmp\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                                spin,
                                myid,
                                i,
                            );
                            if (n2De_new - n2Ds_new) * N3 != n && n != 0 as ::core::ffi::c_int {
                                'port_c_scope_33580: {
                                    printf(
                                        b"Warning!!: the restart files were not properly read\n\0"
                                            as *const u8
                                            as *const ::core::ffi::c_char,
                                    );
                                }
                            }
                            if n != 0 as ::core::ffi::c_int {
                                'port_c_scope_33529: {
                                    fp2 = fopen(
                                        &raw mut fileCD2 as *mut ::core::ffi::c_char,
                                        b"wb\0" as *const u8 as *const ::core::ffi::c_char,
                                    ) as *mut FILE;
                                    if !fp2.is_null() {
                                        'port_c_scope_33532: {
                                            fwrite(
                                                tmp_array1 as *const ::core::ffi::c_void,
                                                ::core::mem::size_of::<::core::ffi::c_double>()
                                                    as size_t,
                                                n as size_t,
                                                fp2,
                                            );
                                            fclose(fp2);
                                        }
                                    } else {
                                        'port_c_scope_33533: {
                                            printf(
                                                b"Could not open a file %s\n\0" as *const u8
                                                    as *const ::core::ffi::c_char,
                                                &raw mut fileCD2 as *mut ::core::ffi::c_char,
                                            );
                                        }
                                    }
                                }
                            }
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    sprintf(
        &raw mut file_check as *mut ::core::ffi::c_char,
        b"%s%s_rst/%s.crst_check\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
    );
    fp = fopen(
        &raw mut file_check as *mut ::core::ffi::c_char,
        b"w\0" as *const u8 as *const ::core::ffi::c_char,
    ) as *mut FILE;
    if !fp.is_null() {
        'port_c_scope_33452: {
            fprintf(
                fp,
                b"%d %d %d %d\0" as *const u8 as *const ::core::ffi::c_char,
                numprocs_new,
                N1,
                N2,
                N3,
            );
            fclose(fp);
        }
    } else {
        'port_c_scope_33453: {
            printf(
                b"Failure of saving %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                &raw mut file_check as *mut ::core::ffi::c_char,
            );
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_33350: {
            'port_c_scope_33351: {
                spin = 0 as ::core::ffi::c_int;
                while spin <= CGlobals::SpinP_switch {
                    'port_c_scope_33355: {
                        'port_c_scope_33356: {
                            ID = 0 as ::core::ffi::c_int;
                            while ID < numprocs_old {
                                'port_c_scope_33360: {
                                    'port_c_scope_33361: {
                                        i = 0 as ::core::ffi::c_int;
                                        while i < CGlobals::Extrapolated_Charge_History {
                                            'port_c_scope_33365: {
                                                sprintf(
                                                    &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                                    b"%s%s_rst/%s.crst%i_%i_%i\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                    &raw mut CGlobals::filepath
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::restart_filename
                                                        as *mut ::core::ffi::c_char,
                                                    &raw mut CGlobals::restart_filename
                                                        as *mut ::core::ffi::c_char,
                                                    spin,
                                                    ID,
                                                    i,
                                                );
                                                fp = fopen(
                                                    &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                                    b"r\0" as *const u8
                                                        as *const ::core::ffi::c_char,
                                                )
                                                    as *mut FILE;
                                                if !fp.is_null() {
                                                    'port_c_scope_33370: {
                                                        fclose(fp);
                                                        remove(
                                                            &raw mut fileCD1
                                                                as *mut ::core::ffi::c_char,
                                                        );
                                                    }
                                                }
                                            }
                                            i += 1;
                                        }
                                    }
                                }
                                ID += 1;
                            }
                        }
                    }
                    spin += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    'port_c_scope_32813: {
        spin = 0 as ::core::ffi::c_int;
        while spin <= CGlobals::SpinP_switch {
            'port_c_scope_33270: {
                'port_c_scope_33271: {
                    i = 0 as ::core::ffi::c_int;
                    while i < CGlobals::Extrapolated_Charge_History {
                        'port_c_scope_33275: {
                            sprintf(
                                &raw mut fileCD1 as *mut ::core::ffi::c_char,
                                b"%s%s_rst/%s.crst%i_%i_%i\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                                spin,
                                myid,
                                i,
                            );
                            sprintf(
                                &raw mut fileCD2 as *mut ::core::ffi::c_char,
                                b"%s%s_rst/%s.crst%i_%i_%i_tmp\0" as *const u8
                                    as *const ::core::ffi::c_char,
                                &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                                &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                                spin,
                                myid,
                                i,
                            );
                            rename(
                                &raw mut fileCD2 as *mut ::core::ffi::c_char,
                                &raw mut fileCD1 as *mut ::core::ffi::c_char,
                            );
                        }
                        i += 1;
                    }
                }
            }
            spin += 1;
        }
    }
    n = 0 as ::core::ffi::c_int;
    'port_c_scope_32815: {
        ID = IDs_old;
        while ID <= IDe_old {
            'port_c_scope_33052: {
                n2Ds_old = (ID * N2D + numprocs_old - 1 as ::core::ffi::c_int) / numprocs_old;
                n2De_old = ((ID + 1 as ::core::ffi::c_int) * N2D + numprocs_old
                    - 1 as ::core::ffi::c_int)
                    / numprocs_old;
                num = (n2De_old - n2Ds_old) * N3;
                tmp_array0 = malloc(
                    (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
                        .wrapping_mul(num as size_t),
                ) as *mut ::core::ffi::c_double;
                sprintf(
                    &raw mut fileCD1 as *mut ::core::ffi::c_char,
                    b"%s%s_rst/%s.adrst%i\0" as *const u8 as *const ::core::ffi::c_char,
                    &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                    &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                    ID,
                );
                fp = fopen(
                    &raw mut fileCD1 as *mut ::core::ffi::c_char,
                    b"rb\0" as *const u8 as *const ::core::ffi::c_char,
                ) as *mut FILE;
                if !fp.is_null() {
                    'port_c_scope_33068: {
                        fread(
                            tmp_array0 as *mut ::core::ffi::c_void,
                            ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                            num as size_t,
                            fp,
                        );
                        fclose(fp);
                        'port_c_scope_33071: {
                            n2D = n2Ds_old;
                            while n2D < n2De_old {
                                'port_c_scope_33075: {
                                    if n2Ds_new <= n2D && n2D < n2De_new {
                                        'port_c_scope_33078: {
                                            'port_c_scope_33079: {
                                                n3 = 0 as ::core::ffi::c_int;
                                                while n3 < N3 {
                                                    'port_c_scope_33083: {
                                                        m = (n2D - n2Ds_old) * N3 + n3;
                                                        *tmp_array1.offset(n as isize) =
                                                            *tmp_array0.offset(m as isize);
                                                        n += 1;
                                                    }
                                                    n3 += 1;
                                                }
                                            }
                                        }
                                    }
                                }
                                n2D += 1;
                            }
                        }
                    }
                }
                free(tmp_array0 as *mut ::core::ffi::c_void);
            }
            ID += 1;
        }
    }
    sprintf(
        &raw mut fileCD2 as *mut ::core::ffi::c_char,
        b"%s%s_rst/%s.adrst%i_tmp\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        myid,
    );
    if (n2De_new - n2Ds_new) * N3 != n && n != 0 as ::core::ffi::c_int {
        'port_c_scope_33009: {
            printf(
                b"Warning!!: the restart files were not properly read\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    if n != 0 as ::core::ffi::c_int {
        'port_c_scope_32955: {
            fp2 = fopen(
                &raw mut fileCD2 as *mut ::core::ffi::c_char,
                b"wb\0" as *const u8 as *const ::core::ffi::c_char,
            ) as *mut FILE;
            if !fp2.is_null() {
                'port_c_scope_32958: {
                    fwrite(
                        tmp_array1 as *const ::core::ffi::c_void,
                        ::core::mem::size_of::<::core::ffi::c_double>() as size_t,
                        n as size_t,
                        fp2,
                    );
                    fclose(fp2);
                }
            } else {
                'port_c_scope_32959: {
                    printf(
                        b"Could not open a file %s\n\0" as *const u8 as *const ::core::ffi::c_char,
                        &raw mut fileCD2 as *mut ::core::ffi::c_char,
                    );
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    if myid == 0 as ::core::ffi::c_int {
        'port_c_scope_32881: {
            'port_c_scope_32882: {
                ID = 0 as ::core::ffi::c_int;
                while ID < numprocs_old {
                    'port_c_scope_32886: {
                        sprintf(
                            &raw mut fileCD1 as *mut ::core::ffi::c_char,
                            b"%s%s_rst/%s.adrst%i\0" as *const u8 as *const ::core::ffi::c_char,
                            &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                            &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
                            ID,
                        );
                        fp = fopen(
                            &raw mut fileCD1 as *mut ::core::ffi::c_char,
                            b"r\0" as *const u8 as *const ::core::ffi::c_char,
                        ) as *mut FILE;
                        if !fp.is_null() {
                            'port_c_scope_32891: {
                                fclose(fp);
                                remove(&raw mut fileCD1 as *mut ::core::ffi::c_char);
                            }
                        }
                    }
                    ID += 1;
                }
            }
        }
    }
    MPI_Barrier(CGlobals::mpi_comm_level1);
    sprintf(
        &raw mut fileCD1 as *mut ::core::ffi::c_char,
        b"%s%s_rst/%s.adrst%i\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        myid,
    );
    sprintf(
        &raw mut fileCD2 as *mut ::core::ffi::c_char,
        b"%s%s_rst/%s.adrst%i_tmp\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::filepath as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        &raw mut CGlobals::restart_filename as *mut ::core::ffi::c_char,
        myid,
    );
    rename(
        &raw mut fileCD2 as *mut ::core::ffi::c_char,
        &raw mut fileCD1 as *mut ::core::ffi::c_char,
    );
    free(tmp_array1 as *mut ::core::ffi::c_void);
}
unsafe extern "C" fn Set_In_First_Cell() {
    let mut i: ::core::ffi::c_int = 0;
    let mut Gc_AN: ::core::ffi::c_int = 0;
    let mut itmp: ::core::ffi::c_int = 0;
    let mut Cxyz: [::core::ffi::c_double; 4] = [0.; 4];
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut xc: ::core::ffi::c_double = 0.;
    let mut yc: ::core::ffi::c_double = 0.;
    let mut zc: ::core::ffi::c_double = 0.;
    let mut CellV: ::core::ffi::c_double = 0.;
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
    CGlobals::Cell_Volume = fabs(CellV);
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
    xc = 0.0f64;
    yc = 0.0f64;
    zc = 0.0f64;
    'port_c_scope_11673: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_12209: {
                xc += *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize);
                yc += *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize);
                zc += *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize);
            }
            Gc_AN += 1;
        }
    }
    xc = xc / CGlobals::atomnum as ::core::ffi::c_double;
    yc = yc / CGlobals::atomnum as ::core::ffi::c_double;
    zc = zc / CGlobals::atomnum as ::core::ffi::c_double;
    CGlobals::X_Center_Coordinate = xc;
    CGlobals::Y_Center_Coordinate = yc;
    CGlobals::Z_Center_Coordinate = zc;
    'port_c_scope_11680: {
        Gc_AN = 1 as ::core::ffi::c_int;
        while Gc_AN <= CGlobals::atomnum {
            'port_c_scope_11684: {
                Cxyz[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    - xc;
                Cxyz[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                    - yc;
                Cxyz[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize)
                    - zc;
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
                'port_c_scope_11691: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_11906: {
                            if 1.0f64
                                < fabs(
                                    *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                        .offset(i as isize),
                                )
                            {
                                'port_c_scope_11909: {
                                    if 0.0f64
                                        <= *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                            .offset(i as isize)
                                    {
                                        'port_c_scope_11912: {
                                            itmp = *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                .offset(i as isize)
                                                as ::core::ffi::c_int;
                                            *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                .offset(i as isize) = *(*CGlobals::Cell_Gxyz
                                                .offset(Gc_AN as isize))
                                            .offset(i as isize)
                                                - itmp as ::core::ffi::c_double;
                                        }
                                    } else {
                                        'port_c_scope_11913: {
                                            itmp = abs(*(*CGlobals::Cell_Gxyz
                                                .offset(Gc_AN as isize))
                                            .offset(i as isize)
                                                as ::core::ffi::c_int)
                                                + 1 as ::core::ffi::c_int;
                                            *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                                                .offset(i as isize) = *(*CGlobals::Cell_Gxyz
                                                .offset(Gc_AN as isize))
                                            .offset(i as isize)
                                                + itmp as ::core::ffi::c_double;
                                        }
                                    }
                                }
                            }
                        }
                        i += 1;
                    }
                }
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(1 as ::core::ffi::c_int as isize) = *(*CGlobals::Cell_Gxyz
                    .offset(Gc_AN as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [1 as ::core::ffi::c_int as usize]
                    + *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [1 as ::core::ffi::c_int as usize]
                    + xc;
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(2 as ::core::ffi::c_int as isize) = *(*CGlobals::Cell_Gxyz
                    .offset(Gc_AN as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [2 as ::core::ffi::c_int as usize]
                    + *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [2 as ::core::ffi::c_int as usize]
                    + yc;
                *(*CGlobals::Gxyz.offset(Gc_AN as isize))
                    .offset(3 as ::core::ffi::c_int as isize) = *(*CGlobals::Cell_Gxyz
                    .offset(Gc_AN as isize))
                .offset(1 as ::core::ffi::c_int as isize)
                    * CGlobals::tv[1 as ::core::ffi::c_int as usize]
                        [3 as ::core::ffi::c_int as usize]
                    + *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                        .offset(2 as ::core::ffi::c_int as isize)
                        * CGlobals::tv[2 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + *(*CGlobals::Cell_Gxyz.offset(Gc_AN as isize))
                        .offset(3 as ::core::ffi::c_int as isize)
                        * CGlobals::tv[3 as ::core::ffi::c_int as usize]
                            [3 as ::core::ffi::c_int as usize]
                    + zc;
            }
            Gc_AN += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Analyze_Wannier_Projectors(
    mut p: ::core::ffi::c_int,
    mut ctmp: *mut ::core::ffi::c_char,
    mut tmp_Wannier_Pro_SelMat: *mut *mut ::core::ffi::c_int,
    mut tmp_Wannier_Projector_Hybridize_Matrix: *mut *mut *mut ::core::ffi::c_double,
) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut ip: ::core::ffi::c_int = 0;
    let mut num: ::core::ffi::c_int = 0;
    let mut L: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut po_ok: ::core::ffi::c_int = 0;
    let mut Num_Projectors: [::core::ffi::c_int; 100] = [0; 100];
    let mut NumL: [[::core::ffi::c_int; 4]; 100] = [[0; 4]; 100];
    let mut SelMat: [[::core::ffi::c_int; 15]; 100] = [[0; 15]; 100];
    let mut HybridMat: [[[::core::ffi::c_double; 15]; 15]; 100] = [[[0.; 15]; 15]; 100];
    let mut Name_Wannier_Projectors: [[::core::ffi::c_char; 30]; 100] = [[0; 30]; 100];
    let mut c: ::core::ffi::c_char = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    loop {
        c = *ctmp.offset(i as isize);
        if !((c as ::core::ffi::c_int != '\0' as i32 || po <= 1 as ::core::ffi::c_int)
            && i < YOUSO10)
        {
            break;
        }
        'port_c_scope_23941: {
            if c as ::core::ffi::c_int == '-' as i32 && po == 0 as ::core::ffi::c_int {
                'port_c_scope_23947: {
                    po = 1 as ::core::ffi::c_int;
                    *(*CGlobals::Wannier_ProSpeName.offset(p as isize)).offset(i as isize) =
                        '\0' as i32 as ::core::ffi::c_char;
                    ip = i;
                }
            } else if po == 0 as ::core::ffi::c_int {
                'port_c_scope_23950: {
                    *(*CGlobals::Wannier_ProSpeName.offset(p as isize)).offset(i as isize) =
                        *ctmp.offset(i as isize);
                }
            } else if po == 1 as ::core::ffi::c_int {
                'port_c_scope_23953: {
                    *(*CGlobals::Wannier_ProName.offset(p as isize))
                        .offset((i - ip - 1 as ::core::ffi::c_int) as isize) =
                        *ctmp.offset(i as isize);
                }
            } else if c as ::core::ffi::c_int == '\n' as i32 {
                'port_c_scope_23956: {
                    po = 2 as ::core::ffi::c_int;
                    *(*CGlobals::Wannier_ProName.offset(p as isize))
                        .offset((i - ip - 1 as ::core::ffi::c_int) as isize) =
                        '\0' as i32 as ::core::ffi::c_char;
                }
            }
            i += 1;
        }
    }
    if myid == Host_ID {
        'port_c_scope_23918: {
            printf(
                b"Projector name %s, orbitals %s.\n\0" as *const u8 as *const ::core::ffi::c_char,
                *CGlobals::Wannier_ProSpeName.offset(p as isize),
                *CGlobals::Wannier_ProName.offset(p as isize),
            );
        }
    }
    po = 0 as ::core::ffi::c_int;
    'port_c_scope_19988: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::SpeciesNum {
            'port_c_scope_23563: {
                if strcmp(
                    *CGlobals::Wannier_ProSpeName.offset(p as isize),
                    *CGlobals::SpeName.offset(i as isize),
                ) == 0 as ::core::ffi::c_int
                {
                    'port_c_scope_23566: {
                        po = 1 as ::core::ffi::c_int;
                        *CGlobals::WannierPro2SpeciesNum.offset(p as isize) = i;
                        po_ok = 0 as ::core::ffi::c_int;
                        if *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(4 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                        {
                            po_ok = 1 as ::core::ffi::c_int;
                        }
                        if *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(4 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                        {
                            po_ok = 2 as ::core::ffi::c_int;
                        }
                        if *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(4 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                        {
                            po_ok = 3 as ::core::ffi::c_int;
                        }
                        if *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                            .offset(0 as ::core::ffi::c_int as isize)
                            == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize)
                                == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize)
                                == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize)
                                == 1 as ::core::ffi::c_int
                            && *(*CGlobals::Spe_Num_Basis.offset(i as isize))
                                .offset(4 as ::core::ffi::c_int as isize)
                                == 0 as ::core::ffi::c_int
                        {
                            po_ok = 4 as ::core::ffi::c_int;
                        }
                        if po_ok == 0 as ::core::ffi::c_int {
                            'port_c_scope_23576: {
                                if myid == Host_ID {
                                    'port_c_scope_23588: {
                                        printf(
                                            b"Could not assign the multiple projector for the same angular part of '%s'\n\0"
                                                as *const u8 as *const ::core::ffi::c_char,
                                            *CGlobals::Wannier_ProSpeName.offset(p as isize),
                                        );
                                        printf(
                                            b"The following specification can be allowed:\n\0"
                                                as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                        printf(
                                            b"   s1, s1p1, s1p1d1, or s1p1d1f1\n\0" as *const u8
                                                as *const ::core::ffi::c_char,
                                        );
                                    }
                                }
                                MPI_Finalize();
                                exit(0 as ::core::ffi::c_int);
                            }
                        }
                    }
                }
            }
            i += 1;
        }
    }
    if po == 0 as ::core::ffi::c_int {
        'port_c_scope_23529: {
            if myid == Host_ID {
                'port_c_scope_23541: {
                    printf(
                        b"could not find %s among species\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *CGlobals::Wannier_ProSpeName.offset(p as isize),
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    CGlobals::Num_Wannier_Template_Projectors = 24 as ::core::ffi::c_int;
    'port_c_scope_19991: {
        i = 0 as ::core::ffi::c_int;
        while i < CGlobals::Num_Wannier_Template_Projectors {
            'port_c_scope_23491: {
                'port_c_scope_23492: {
                    L = 0 as ::core::ffi::c_int;
                    while L <= 3 as ::core::ffi::c_int {
                        'port_c_scope_23496: {
                            NumL[i as usize][L as usize] = 0 as ::core::ffi::c_int;
                        }
                        L += 1;
                    }
                }
            }
            i += 1;
        }
    }
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(0 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"s\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[0 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    HybridMat[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"px\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[1 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    HybridMat[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"py\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[2 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    HybridMat[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"pz\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[3 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    HybridMat[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(4 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"dz2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[4 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[4 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    HybridMat[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(5 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"dx2-y2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[5 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[5 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[5 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    HybridMat[5 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(6 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"dxy\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[6 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[6 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[6 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    HybridMat[6 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(7 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"dxz\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[7 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[7 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[7 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    HybridMat[7 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(8 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"dyz\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[8 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[8 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[8 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        4 as ::core::ffi::c_int;
    HybridMat[8 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(9 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"fz3\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[9 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[9 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[9 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    HybridMat[9 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(10 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"fxz2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[10 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[10 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[10 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    HybridMat[10 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(11 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"fyz2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[11 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[11 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[11 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    HybridMat[11 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(12 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"fzx2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[12 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[12 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[12 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    HybridMat[12 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(13 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"fxyz\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[13 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[13 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[13 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        4 as ::core::ffi::c_int;
    HybridMat[13 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(14 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"fx3-3xy2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[14 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[14 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[14 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        5 as ::core::ffi::c_int;
    HybridMat[14 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(15 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"f3yx2-y3\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[15 as ::core::ffi::c_int as usize] = 1 as ::core::ffi::c_int;
    NumL[15 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[15 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        6 as ::core::ffi::c_int;
    HybridMat[15 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(16 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"sp\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[16 as ::core::ffi::c_int as usize] = 2 as ::core::ffi::c_int;
    NumL[16 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[16 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[16 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[16 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    HybridMat[16 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[16 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[16 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[16 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(2.0f64);
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(17 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"sp2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[17 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    NumL[17 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[17 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[17 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[17 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[17 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    HybridMat[17 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(6.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(6.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(2.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 2.0f64 / sqrt(6.0f64);
    HybridMat[17 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(18 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"sp3\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[18 as ::core::ffi::c_int as usize] = 4 as ::core::ffi::c_int;
    NumL[18 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[18 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[18 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[18 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[18 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    SelMat[18 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    HybridMat[18 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = -1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = -1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = -1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = -1.0f64 / 2.0f64;
    HybridMat[18 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 1.0f64 / 2.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(19 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"sp3dz2\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[19 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    NumL[19 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[19 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[19 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[19 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[19 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[19 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    SelMat[19 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    SelMat[19 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        4 as ::core::ffi::c_int;
    HybridMat[19 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(6.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(6.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(2.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 2.0f64 / sqrt(6.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[19 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(2.0f64);
    HybridMat[19 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(20 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"sp3deg\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[20 as ::core::ffi::c_int as usize] = 6 as ::core::ffi::c_int;
    NumL[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    SelMat[20 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    SelMat[20 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        4 as ::core::ffi::c_int;
    SelMat[20 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        5 as ::core::ffi::c_int;
    HybridMat[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(6.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(2.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(12.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = 0.5f64;
    HybridMat[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(6.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(12.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = 0.5f64;
    HybridMat[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(6.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(2.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(12.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = -0.5f64;
    HybridMat[20 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(6.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(12.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = -0.5f64;
    HybridMat[20 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(6.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = -1.0f64 / sqrt(2.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(6.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[20 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [3 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(2.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [4 as ::core::ffi::c_int as usize] = 1.0f64 / sqrt(3.0f64);
    HybridMat[20 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize]
        [5 as ::core::ffi::c_int as usize] = 0.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(21 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"p\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[21 as ::core::ffi::c_int as usize] = 3 as ::core::ffi::c_int;
    NumL[21 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    NumL[21 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    NumL[21 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[21 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[21 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[21 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    HybridMat[21 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 1.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 1.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [0 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [1 as ::core::ffi::c_int as usize] = 0.0f64;
    HybridMat[21 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize]
        [2 as ::core::ffi::c_int as usize] = 1.0f64;
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(22 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"d\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[22 as ::core::ffi::c_int as usize] = 5 as ::core::ffi::c_int;
    NumL[22 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    NumL[22 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    NumL[22 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[22 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[22 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[22 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    SelMat[22 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    SelMat[22 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        4 as ::core::ffi::c_int;
    'port_c_scope_20231: {
        i = 0 as ::core::ffi::c_int;
        while i <= 4 as ::core::ffi::c_int {
            'port_c_scope_20715: {
                'port_c_scope_20716: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 4 as ::core::ffi::c_int {
                        'port_c_scope_20720: {
                            HybridMat[22 as ::core::ffi::c_int as usize][i as usize][j as usize] =
                                0.0f64;
                            if i == j {
                                HybridMat[22 as ::core::ffi::c_int as usize][i as usize]
                                    [j as usize] = 1.0f64;
                            }
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    strcpy(
        &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
            .offset(23 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_char,
        b"f\0" as *const u8 as *const ::core::ffi::c_char,
    );
    Num_Projectors[23 as ::core::ffi::c_int as usize] = 7 as ::core::ffi::c_int;
    NumL[23 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    NumL[23 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    NumL[23 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    NumL[23 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[23 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize] =
        0 as ::core::ffi::c_int;
    SelMat[23 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        1 as ::core::ffi::c_int;
    SelMat[23 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2 as ::core::ffi::c_int;
    SelMat[23 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        3 as ::core::ffi::c_int;
    SelMat[23 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize] =
        4 as ::core::ffi::c_int;
    SelMat[23 as ::core::ffi::c_int as usize][5 as ::core::ffi::c_int as usize] =
        5 as ::core::ffi::c_int;
    SelMat[23 as ::core::ffi::c_int as usize][6 as ::core::ffi::c_int as usize] =
        6 as ::core::ffi::c_int;
    'port_c_scope_20245: {
        i = 0 as ::core::ffi::c_int;
        while i <= 6 as ::core::ffi::c_int {
            'port_c_scope_20540: {
                'port_c_scope_20541: {
                    j = 0 as ::core::ffi::c_int;
                    while j <= 6 as ::core::ffi::c_int {
                        'port_c_scope_20545: {
                            HybridMat[23 as ::core::ffi::c_int as usize][i as usize][j as usize] =
                                0.0f64;
                            if i == j {
                                HybridMat[23 as ::core::ffi::c_int as usize][i as usize]
                                    [j as usize] = 1.0f64;
                            }
                        }
                        j += 1;
                    }
                }
            }
            i += 1;
        }
    }
    po = 0 as ::core::ffi::c_int;
    i = 0 as ::core::ffi::c_int;
    loop {
        'port_c_scope_20288: {
            if strcmp(
                &raw mut *(&raw mut Name_Wannier_Projectors as *mut [::core::ffi::c_char; 30])
                    .offset(i as isize) as *mut ::core::ffi::c_char,
                *CGlobals::Wannier_ProName.offset(p as isize),
            ) == 0 as ::core::ffi::c_int
            {
                'port_c_scope_20305: {
                    po = 1 as ::core::ffi::c_int;
                    num = Num_Projectors[i as usize];
                    *CGlobals::Wannier_ProName2Num.offset(p as isize) = i;
                    *CGlobals::Wannier_Num_Pro.offset(p as isize) = Num_Projectors[i as usize];
                    *(*CGlobals::Wannier_NumL_Pro.offset(p as isize))
                        .offset(0 as ::core::ffi::c_int as isize) =
                        NumL[i as usize][0 as ::core::ffi::c_int as usize];
                    *(*CGlobals::Wannier_NumL_Pro.offset(p as isize))
                        .offset(1 as ::core::ffi::c_int as isize) =
                        NumL[i as usize][1 as ::core::ffi::c_int as usize];
                    *(*CGlobals::Wannier_NumL_Pro.offset(p as isize))
                        .offset(2 as ::core::ffi::c_int as isize) =
                        NumL[i as usize][2 as ::core::ffi::c_int as usize];
                    *(*CGlobals::Wannier_NumL_Pro.offset(p as isize))
                        .offset(3 as ::core::ffi::c_int as isize) =
                        NumL[i as usize][3 as ::core::ffi::c_int as usize];
                    'port_c_scope_20314: {
                        j = 0 as ::core::ffi::c_int;
                        while j < num {
                            'port_c_scope_20318: {
                                *(*tmp_Wannier_Pro_SelMat.offset(p as isize)).offset(j as isize) =
                                    SelMat[i as usize][j as usize];
                                'port_c_scope_20320: {
                                    k = 0 as ::core::ffi::c_int;
                                    while k < num {
                                        'port_c_scope_20324: {
                                            *(*(*tmp_Wannier_Projector_Hybridize_Matrix
                                                .offset(p as isize))
                                            .offset(j as isize))
                                            .offset(k as isize) =
                                                HybridMat[i as usize][j as usize][k as usize];
                                        }
                                        k += 1;
                                    }
                                }
                            }
                            j += 1;
                        }
                    }
                }
            }
            i += 1;
        }
        if !(po == 0 as ::core::ffi::c_int && i < CGlobals::Num_Wannier_Template_Projectors) {
            break;
        }
    }
    if po == 0 as ::core::ffi::c_int {
        'port_c_scope_20255: {
            if myid == Host_ID {
                'port_c_scope_20267: {
                    printf(
                        b"Error:WF could not find %s among defined projectors\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        *CGlobals::Wannier_ProName.offset(p as isize),
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    return num;
}
#[no_mangle]
pub unsafe extern "C" fn SpeciesString2int(mut p: ::core::ffi::c_int) {
    let mut i: ::core::ffi::c_int = 0;
    let mut l: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut base: ::core::ffi::c_int = 0;
    let mut tmp: ::core::ffi::c_int = 0;
    let mut nlist: [::core::ffi::c_int; 10] = [0; 10];
    let mut c: ::core::ffi::c_char = 0;
    let mut cstr: [::core::ffi::c_char; 1500] = [0; 1500];
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    'port_c_scope_49766: {
        i = 0 as ::core::ffi::c_int;
        while i < 10 as ::core::ffi::c_int {
            nlist[i as usize] = 0 as ::core::ffi::c_int;
            i += 1;
        }
    }
    sprintf(
        *CGlobals::SpeBasisName.offset(p as isize),
        b"\0" as *const u8 as *const ::core::ffi::c_char,
    );
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    loop {
        c = *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize);
        if !((c as ::core::ffi::c_int != '\0' as i32 || po == 0 as ::core::ffi::c_int)
            && i < YOUSO10)
        {
            break;
        }
        'port_c_scope_50631: {
            if c as ::core::ffi::c_int == '-' as i32 {
                'port_c_scope_50663: {
                    po = 1 as ::core::ffi::c_int;
                    *(*CGlobals::SpeBasisName.offset(p as isize)).offset(i as isize) =
                        '\0' as i32 as ::core::ffi::c_char;
                }
            }
            if po == 0 as ::core::ffi::c_int {
                *(*CGlobals::SpeBasisName.offset(p as isize)).offset(i as isize) =
                    *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize);
            }
            i += 1;
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout && myid == Host_ID {
        'port_c_scope_50609: {
            printf(
                b"<Input_std>  SpeBasisName=%s\n\0" as *const u8 as *const ::core::ffi::c_char,
                *CGlobals::SpeBasisName.offset(p as isize),
            );
        }
    }
    'port_c_scope_49772: {
        l = 0 as ::core::ffi::c_int;
        while l < 5 as ::core::ffi::c_int {
            'port_c_scope_50588: {
                *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize) =
                    0 as ::core::ffi::c_int;
            }
            l += 1;
        }
    }
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    n = 0 as ::core::ffi::c_int;
    loop {
        c = *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize);
        if !(c as ::core::ffi::c_int != '\0' as i32) {
            break;
        }
        'port_c_scope_50042: {
            if po == 1 as ::core::ffi::c_int {
                'port_c_scope_50068: {
                    if (c as ::core::ffi::c_int == 's' as i32
                        || c as ::core::ffi::c_int == 'p' as i32
                        || c as ::core::ffi::c_int == 'd' as i32
                        || c as ::core::ffi::c_int == 'f' as i32
                        || c as ::core::ffi::c_int == 'g' as i32)
                        && n != 0 as ::core::ffi::c_int
                        && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
                    {
                        'port_c_scope_50462: {
                            *(*CGlobals::Spe_Num_CBasis.offset(p as isize)).offset(l as isize) =
                                0 as ::core::ffi::c_int;
                            base = 1 as ::core::ffi::c_int;
                            'port_c_scope_50465: {
                                k = n - 1 as ::core::ffi::c_int;
                                while 0 as ::core::ffi::c_int <= k {
                                    'port_c_scope_50469: {
                                        *(*CGlobals::Spe_Num_CBasis.offset(p as isize))
                                            .offset(l as isize) += nlist[k as usize] * base;
                                        base *= 10 as ::core::ffi::c_int;
                                    }
                                    k -= 1;
                                }
                            }
                        }
                    }
                    if c as ::core::ffi::c_int == 's' as i32 {
                        'port_c_scope_50072: {
                            l = 0 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'p' as i32 {
                        'port_c_scope_50075: {
                            l = 1 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'd' as i32 {
                        'port_c_scope_50078: {
                            l = 2 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'f' as i32 {
                        'port_c_scope_50081: {
                            l = 3 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else if c as ::core::ffi::c_int == 'g' as i32 {
                        'port_c_scope_50084: {
                            l = 4 as ::core::ffi::c_int;
                            n = 0 as ::core::ffi::c_int;
                        }
                    } else {
                        'port_c_scope_50085: {
                            if CGlobals::Cnt_switch == 0 as ::core::ffi::c_int {
                                'port_c_scope_50088: {
                                    if c as ::core::ffi::c_int == '>' as i32 {
                                        'port_c_scope_50378: {
                                            printf(
                                                b"Format error in Definition of Atomic Species\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            MPI_Finalize();
                                            exit(0 as ::core::ffi::c_int);
                                        }
                                    }
                                    if n == 0 as ::core::ffi::c_int {
                                        'port_c_scope_50200: {
                                            cstr[0 as ::core::ffi::c_int as usize] = c;
                                            cstr[1 as ::core::ffi::c_int as usize] =
                                                '\0' as i32 as ::core::ffi::c_char;
                                            *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                                .offset(l as isize) =
                                                atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                            n += 1;
                                        }
                                    } else if n == 1 as ::core::ffi::c_int {
                                        'port_c_scope_50203: {
                                            cstr[0 as ::core::ffi::c_int as usize] = c;
                                            cstr[1 as ::core::ffi::c_int as usize] =
                                                '\0' as i32 as ::core::ffi::c_char;
                                            tmp = *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                                .offset(l as isize);
                                            *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                                .offset(l as isize) = 10 as ::core::ffi::c_int
                                                * tmp
                                                + atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                            n += 1;
                                        }
                                    } else if n == 2 as ::core::ffi::c_int {
                                        'port_c_scope_50206: {
                                            cstr[0 as ::core::ffi::c_int as usize] = c;
                                            cstr[1 as ::core::ffi::c_int as usize] =
                                                '\0' as i32 as ::core::ffi::c_char;
                                            tmp = *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                                .offset(l as isize);
                                            *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                                .offset(l as isize) = 10 as ::core::ffi::c_int
                                                * tmp
                                                + atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                            n += 1;
                                        }
                                    } else {
                                        'port_c_scope_50207: {
                                            printf(
                                                b"Format error in Definition of Atomic Species\n\0"
                                                    as *const u8
                                                    as *const ::core::ffi::c_char,
                                            );
                                            MPI_Finalize();
                                            exit(0 as ::core::ffi::c_int);
                                        }
                                    }
                                }
                            } else if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
                                'port_c_scope_50091: {
                                    if c as ::core::ffi::c_int == '>' as i32 {
                                        'port_c_scope_50094: {
                                            *(*CGlobals::Spe_Num_Basis.offset(p as isize))
                                                .offset(l as isize) = 0 as ::core::ffi::c_int;
                                            base = 1 as ::core::ffi::c_int;
                                            'port_c_scope_50132: {
                                                k = n - 1 as ::core::ffi::c_int;
                                                while 0 as ::core::ffi::c_int <= k {
                                                    'port_c_scope_50140: {
                                                        *(*CGlobals::Spe_Num_Basis
                                                            .offset(p as isize))
                                                        .offset(l as isize) +=
                                                            nlist[k as usize] * base;
                                                        base *= 10 as ::core::ffi::c_int;
                                                    }
                                                    k -= 1;
                                                }
                                            }
                                            n = 0 as ::core::ffi::c_int;
                                        }
                                    } else {
                                        'port_c_scope_50095: {
                                            cstr[0 as ::core::ffi::c_int as usize] = c;
                                            cstr[1 as ::core::ffi::c_int as usize] =
                                                '\0' as i32 as ::core::ffi::c_char;
                                            nlist[n as usize] =
                                                atoi(&raw mut cstr as *mut ::core::ffi::c_char);
                                            n += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            if *(*CGlobals::SpeBasis.offset(p as isize)).offset(i as isize) as ::core::ffi::c_int
                == '-' as i32
            {
                po = 1 as ::core::ffi::c_int;
            }
            i += 1;
        }
    }
    if n != 0 as ::core::ffi::c_int && CGlobals::Cnt_switch == 1 as ::core::ffi::c_int {
        'port_c_scope_49972: {
            *(*CGlobals::Spe_Num_CBasis.offset(p as isize)).offset(l as isize) =
                0 as ::core::ffi::c_int;
            base = 1 as ::core::ffi::c_int;
            'port_c_scope_49975: {
                k = n - 1 as ::core::ffi::c_int;
                while 0 as ::core::ffi::c_int <= k {
                    'port_c_scope_49979: {
                        *(*CGlobals::Spe_Num_CBasis.offset(p as isize)).offset(l as isize) +=
                            nlist[k as usize] * base;
                        base *= 10 as ::core::ffi::c_int;
                    }
                    k -= 1;
                }
            }
        }
    }
    'port_c_scope_49778: {
        l = 0 as ::core::ffi::c_int;
        while l < 5 as ::core::ffi::c_int {
            'port_c_scope_49798: {
                if *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize)
                    != 0 as ::core::ffi::c_int
                {
                    *CGlobals::Spe_MaxL_Basis.offset(p as isize) = l;
                }
                if *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize)
                    < *(*CGlobals::Spe_Num_CBasis.offset(p as isize)).offset(l as isize)
                {
                    'port_c_scope_49881: {
                        printf(
                            b"# of contracted orbitals are larger than # of primitive oribitals\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                        );
                        printf(
                            b"Primitive=%3d Contracted=%3d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize),
                            *(*CGlobals::Spe_Num_CBasis.offset(p as isize)).offset(l as isize),
                        );
                        MPI_Finalize();
                        exit(0 as ::core::ffi::c_int);
                    }
                }
                if 2 as ::core::ffi::c_int <= CGlobals::level_stdout
                    && CGlobals::Cnt_switch == 0 as ::core::ffi::c_int
                    && myid == Host_ID
                {
                    'port_c_scope_49803: {
                        printf(
                            b"<Input_std>  p=%2d l=%2d Primitive=%3d\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            p,
                            l,
                            *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize),
                        );
                    }
                } else if CGlobals::Cnt_switch == 1 as ::core::ffi::c_int && myid == Host_ID {
                    'port_c_scope_49806: {
                        printf(
                            b"<Input_std>  p=%2d l=%2d Primitive=%3d Contracted=%3d\n\0"
                                as *const u8
                                as *const ::core::ffi::c_char,
                            p,
                            l,
                            *(*CGlobals::Spe_Num_Basis.offset(p as isize)).offset(l as isize),
                            *(*CGlobals::Spe_Num_CBasis.offset(p as isize)).offset(l as isize),
                        );
                    }
                }
            }
            l += 1;
        }
    }
    if 2 as ::core::ffi::c_int <= CGlobals::level_stdout
        || CGlobals::Cnt_switch == 1 as ::core::ffi::c_int
    {
        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
    }
}
#[no_mangle]
pub unsafe extern "C" fn Species2int(mut Species: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    while i < CGlobals::SpeciesNum && po == 0 as ::core::ffi::c_int {
        'port_c_scope_26494: {
            if SEQ(
                Species,
                *CGlobals::SpeName.offset(i as isize) as *mut ::core::ffi::c_char,
            ) == 1 as ::core::ffi::c_int
            {
                'port_c_scope_26505: {
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if po == 0 as ::core::ffi::c_int {
                i += 1;
            }
        }
    }
    if po == 0 as ::core::ffi::c_int {
        'port_c_scope_26457: {
            printf(
                b"Found an undefined species name %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                Species,
            );
            printf(
                b"in Atoms.SpeciesAndCoordinates, Hubbard.U.values, or Number.of.Electrons.Species\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            printf(b"Please check your input file\n\0" as *const u8 as *const ::core::ffi::c_char);
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn OrbPol2int(mut OrbPol: *mut ::core::ffi::c_char) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    let mut opns: [[::core::ffi::c_char; 500]; 3] = [
        ::core::mem::transmute::<
            [u8; 500],
            [::core::ffi::c_char; 500],
        >(
            *b"OFF\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        ::core::mem::transmute::<
            [u8; 500],
            [::core::ffi::c_char; 500],
        >(
            *b"ON\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
        ::core::mem::transmute::<
            [u8; 500],
            [::core::ffi::c_char; 500],
        >(
            *b"EX\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
        ),
    ];
    i = 0 as ::core::ffi::c_int;
    po = 0 as ::core::ffi::c_int;
    ToCapital(OrbPol as *mut ::core::ffi::c_char);
    while i < 3 as ::core::ffi::c_int && po == 0 as ::core::ffi::c_int {
        'port_c_scope_43121: {
            if SEQ(
                OrbPol,
                &raw mut *(&raw mut opns as *mut [::core::ffi::c_char; 500]).offset(i as isize)
                    as *mut ::core::ffi::c_char,
            ) == 1 as ::core::ffi::c_int
            {
                'port_c_scope_43132: {
                    po = 1 as ::core::ffi::c_int;
                }
            }
            if po == 0 as ::core::ffi::c_int {
                i += 1;
            }
        }
    }
    if po == 0 as ::core::ffi::c_int {
        'port_c_scope_43092: {
            printf(
                b"Invalid flag for LDA+U (Atoms.SpeciesAndCoordinates)  %s\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                OrbPol,
            );
            printf(b"Please check your input file\n\0" as *const u8 as *const ::core::ffi::c_char);
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    return i;
}
#[no_mangle]
pub unsafe extern "C" fn ToCapital(mut s: *mut ::core::ffi::c_char) -> *mut ::core::ffi::c_char {
    let mut p: *mut ::core::ffi::c_char = ::core::ptr::null_mut::<::core::ffi::c_char>();
    'port_c_scope_43175: {
        p = s;
        while *p != 0 {
            *p = toupper(*p as ::core::ffi::c_int) as ::core::ffi::c_char;
            p = p.offset(1);
        }
    }
    return s;
}
#[no_mangle]
pub unsafe extern "C" fn kpath_changeunit(
    mut tv: *mut [::core::ffi::c_double; 4],
    mut tv0: *mut [::core::ffi::c_double; 4],
    mut Band_Nkpath: ::core::ffi::c_int,
    mut Band_kpath: *mut *mut *mut ::core::ffi::c_double,
) {
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut CellV: ::core::ffi::c_double = 0.;
    let mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut rtv0: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Cross_Product(
        &raw mut *tv.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *tv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    Cross_Product(
        &raw mut *tv.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv0.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *tv0.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    Cross_Product(
        &raw mut *tv0.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv0[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv0[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv0[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv0.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv0[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv0[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv0[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv0.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv0[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv0[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv0[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    if myid == Host_ID {
        'port_c_scope_31283: {
            printf(b"kpath (converted)\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    'port_c_scope_30898: {
        i = 1 as ::core::ffi::c_int;
        while i <= Band_Nkpath {
            'port_c_scope_30902: {
                'port_c_scope_30903: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        tmp[j as usize] = *(*(*Band_kpath.offset(i as isize))
                            .offset(1 as ::core::ffi::c_int as isize))
                        .offset(j as isize);
                        j += 1;
                    }
                }
                'port_c_scope_30904: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_31139: {
                            r = tmp[1 as ::core::ffi::c_int as usize]
                                * Dot_Product(
                                    &raw mut *tv.offset(j as isize) as *mut ::core::ffi::c_double,
                                    &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                )
                                + tmp[2 as ::core::ffi::c_int as usize]
                                    * Dot_Product(
                                        &raw mut *tv.offset(j as isize)
                                            as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    )
                                + tmp[3 as ::core::ffi::c_int as usize]
                                    * Dot_Product(
                                        &raw mut *tv.offset(j as isize)
                                            as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    );
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(j as isize) = r / Dot_Product(
                                &raw mut *tv.offset(j as isize) as *mut ::core::ffi::c_double,
                                &raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
                                    .offset(j as isize)
                                    as *mut ::core::ffi::c_double,
                            );
                        }
                        j += 1;
                    }
                }
                'port_c_scope_30905: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        tmp[j as usize] = *(*(*Band_kpath.offset(i as isize))
                            .offset(2 as ::core::ffi::c_int as isize))
                        .offset(j as isize);
                        j += 1;
                    }
                }
                'port_c_scope_30906: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_30996: {
                            r = tmp[1 as ::core::ffi::c_int as usize]
                                * Dot_Product(
                                    &raw mut *tv.offset(j as isize) as *mut ::core::ffi::c_double,
                                    &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                )
                                + tmp[2 as ::core::ffi::c_int as usize]
                                    * Dot_Product(
                                        &raw mut *tv.offset(j as isize)
                                            as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    )
                                + tmp[3 as ::core::ffi::c_int as usize]
                                    * Dot_Product(
                                        &raw mut *tv.offset(j as isize)
                                            as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    );
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(j as isize) = r / Dot_Product(
                                &raw mut *tv.offset(j as isize) as *mut ::core::ffi::c_double,
                                &raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
                                    .offset(j as isize)
                                    as *mut ::core::ffi::c_double,
                            );
                        }
                        j += 1;
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_30909: {
                        printf(
                            b"(%lf %lf %lf) (%lf %lf %lf)\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(1 as ::core::ffi::c_int as isize),
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(2 as ::core::ffi::c_int as isize),
                            *(*(*Band_kpath.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize))
                            .offset(3 as ::core::ffi::c_int as isize),
                        );
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn kpoint_changeunit(
    mut tv: *mut [::core::ffi::c_double; 4],
    mut tv0: *mut [::core::ffi::c_double; 4],
    mut MO_Nkpoint: ::core::ffi::c_int,
    mut MO_kpoint: *mut *mut ::core::ffi::c_double,
) {
    let mut tmp: [::core::ffi::c_double; 4] = [0.; 4];
    let mut CellV: ::core::ffi::c_double = 0.;
    let mut rtv: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut rtv0: [[::core::ffi::c_double; 4]; 4] = [[0.; 4]; 4];
    let mut i: ::core::ffi::c_int = 0;
    let mut j: ::core::ffi::c_int = 0;
    let mut r: ::core::ffi::c_double = 0.;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    Cross_Product(
        &raw mut *tv.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *tv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    Cross_Product(
        &raw mut *tv.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv0.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    CellV = Dot_Product(
        &raw mut *tv0.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    Cross_Product(
        &raw mut *tv0.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv0[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv0[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv0[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv0.offset(3 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv0[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv0[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv0[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    Cross_Product(
        &raw mut *tv0.offset(1 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut *tv0.offset(2 as ::core::ffi::c_int as isize) as *mut ::core::ffi::c_double,
        &raw mut tmp as *mut ::core::ffi::c_double,
    );
    rtv0[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[1 as ::core::ffi::c_int as usize] / CellV;
    rtv0[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[2 as ::core::ffi::c_int as usize] / CellV;
    rtv0[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize] =
        2.0f64 * PI * tmp[3 as ::core::ffi::c_int as usize] / CellV;
    if myid == Host_ID {
        'port_c_scope_29144: {
            printf(
                b"kpoint at which wave functions are calculated (converted)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_28950: {
        i = 0 as ::core::ffi::c_int;
        while i < MO_Nkpoint {
            'port_c_scope_28954: {
                'port_c_scope_28955: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        tmp[j as usize] = *(*MO_kpoint.offset(i as isize)).offset(j as isize);
                        j += 1;
                    }
                }
                'port_c_scope_28956: {
                    j = 1 as ::core::ffi::c_int;
                    while j <= 3 as ::core::ffi::c_int {
                        'port_c_scope_29001: {
                            r = tmp[1 as ::core::ffi::c_int as usize]
                                * Dot_Product(
                                    &raw mut *tv.offset(j as isize) as *mut ::core::ffi::c_double,
                                    &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                        .offset(1 as ::core::ffi::c_int as isize)
                                        as *mut ::core::ffi::c_double,
                                )
                                + tmp[2 as ::core::ffi::c_int as usize]
                                    * Dot_Product(
                                        &raw mut *tv.offset(j as isize)
                                            as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                            .offset(2 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    )
                                + tmp[3 as ::core::ffi::c_int as usize]
                                    * Dot_Product(
                                        &raw mut *tv.offset(j as isize)
                                            as *mut ::core::ffi::c_double,
                                        &raw mut *(&raw mut rtv0 as *mut [::core::ffi::c_double; 4])
                                            .offset(3 as ::core::ffi::c_int as isize)
                                            as *mut ::core::ffi::c_double,
                                    );
                            *(*MO_kpoint.offset(i as isize)).offset(j as isize) = r / Dot_Product(
                                &raw mut *tv.offset(j as isize) as *mut ::core::ffi::c_double,
                                &raw mut *(&raw mut rtv as *mut [::core::ffi::c_double; 4])
                                    .offset(j as isize)
                                    as *mut ::core::ffi::c_double,
                            );
                        }
                        j += 1;
                    }
                }
                if myid == Host_ID {
                    'port_c_scope_28959: {
                        printf(
                            b"%lf %lf %lf\n\0" as *const u8 as *const ::core::ffi::c_char,
                            *(*MO_kpoint.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*MO_kpoint.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *(*MO_kpoint.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize),
                        );
                    }
                }
            }
            i += 1;
        }
    };
}
#[no_mangle]
pub unsafe extern "C" fn Set_Cluster_UnitCell(
    mut tv: *mut [::core::ffi::c_double; 4],
    mut unitflag: ::core::ffi::c_int,
) {
    let mut fp: *mut FILE = ::core::ptr::null_mut::<FILE>();
    let mut i: ::core::ffi::c_int = 0;
    let mut id: ::core::ffi::c_int = 0;
    let mut spe: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    let mut sperc: *mut ::core::ffi::c_double = ::core::ptr::null_mut::<::core::ffi::c_double>();
    let mut min: [::core::ffi::c_double; 4] = [0.; 4];
    let mut max: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gmin: [::core::ffi::c_double; 4] = [0.; 4];
    let mut gmax: [::core::ffi::c_double; 4] = [0.; 4];
    let mut FN_PAO: [::core::ffi::c_char; 500] = [0; 500];
    let mut ExtPAO: [::core::ffi::c_char; 500] = ::core::mem::transmute::<
        [u8; 500],
        [::core::ffi::c_char; 500],
    >(
        *b".pao\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
    );
    let mut DirPAO: [::core::ffi::c_char; 500] = [0; 500];
    let mut margin: ::core::ffi::c_double = 1.10f64;
    let mut unit: ::core::ffi::c_double = 0.;
    let mut unitstr: [*mut ::core::ffi::c_char; 2] = [
        b"Ang.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
        b"a.u.\0" as *const u8 as *const ::core::ffi::c_char as *mut ::core::ffi::c_char,
    ];
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    sprintf(
        &raw mut DirPAO as *mut ::core::ffi::c_char,
        b"%s/PAO/\0" as *const u8 as *const ::core::ffi::c_char,
        &raw mut CGlobals::DFT_DATA_PATH as *mut ::core::ffi::c_char,
    );
    unit = 1.0f64;
    if unitflag == 0 as ::core::ffi::c_int {
        unit = BohrR;
    }
    sperc = malloc(
        (::core::mem::size_of::<::core::ffi::c_double>() as size_t)
            .wrapping_mul(CGlobals::SpeciesNum as size_t),
    ) as *mut ::core::ffi::c_double;
    'port_c_scope_41327: {
        spe = 0 as ::core::ffi::c_int;
        while spe < CGlobals::SpeciesNum {
            'port_c_scope_42030: {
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
                    'port_c_scope_42034: {
                        input_open(&raw mut FN_PAO as *mut ::core::ffi::c_char);
                        input_double(
                            b"radial.cutoff.pao\0" as *const u8 as *const ::core::ffi::c_char,
                            sperc.offset(spe as isize) as *mut ::core::ffi::c_double,
                            0.0f64,
                        );
                        input_close();
                        fclose(fp);
                    }
                } else {
                    'port_c_scope_42035: {
                        if myid == Host_ID {
                            'port_c_scope_42047: {
                                printf(
                                    b"Set_Cluster_UnitCell: can not open %s\n\0" as *const u8
                                        as *const ::core::ffi::c_char,
                                    &raw mut FN_PAO as *mut ::core::ffi::c_char,
                                );
                            }
                        }
                        MPI_Finalize();
                        exit(0 as ::core::ffi::c_int);
                    }
                }
            }
            spe += 1;
        }
    }
    if CGlobals::level_stdout >= 2 as ::core::ffi::c_int {
        'port_c_scope_41989: {
            'port_c_scope_41990: {
                spe = 0 as ::core::ffi::c_int;
                while spe < CGlobals::SpeciesNum {
                    'port_c_scope_41994: {
                        printf(
                            b"<Set_Cluster_UnitCell> %d %s rc=%lf\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            spe,
                            *CGlobals::SpeName.offset(spe as isize),
                            *sperc.offset(spe as isize),
                        );
                    }
                    spe += 1;
                }
            }
        }
    }
    if CGlobals::level_stdout >= 2 as ::core::ffi::c_int {
        'port_c_scope_41978: {
            printf(
                b"<Set_Cluster_UnitCell> x y z   Rc\n\0" as *const u8 as *const ::core::ffi::c_char,
            );
        }
    }
    'port_c_scope_41330: {
        i = 1 as ::core::ffi::c_int;
        while i <= 3 as ::core::ffi::c_int {
            'port_c_scope_41947: {
                gmin[i as usize] =
                    *(*CGlobals::Gxyz.offset(1 as ::core::ffi::c_int as isize)).offset(i as isize);
                gmax[i as usize] = gmin[i as usize];
            }
            i += 1;
        }
    }
    'port_c_scope_41331: {
        i = 1 as ::core::ffi::c_int;
        while i <= CGlobals::atomnum {
            'port_c_scope_41609: {
                id = *CGlobals::WhatSpecies.offset(i as isize);
                if CGlobals::level_stdout >= 2 as ::core::ffi::c_int {
                    'port_c_scope_41885: {
                        printf(
                            b"<Set_Cluster_UnitCell> %lf %lf %lf %lf\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            *(*CGlobals::Gxyz.offset(i as isize))
                                .offset(1 as ::core::ffi::c_int as isize),
                            *(*CGlobals::Gxyz.offset(i as isize))
                                .offset(2 as ::core::ffi::c_int as isize),
                            *(*CGlobals::Gxyz.offset(i as isize))
                                .offset(3 as ::core::ffi::c_int as isize),
                            *sperc.offset(id as isize),
                        );
                    }
                }
                min[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(i as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    - *sperc.offset(id as isize);
                min[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(i as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                    - *sperc.offset(id as isize);
                min[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(i as isize))
                    .offset(3 as ::core::ffi::c_int as isize)
                    - *sperc.offset(id as isize);
                max[1 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(i as isize))
                    .offset(1 as ::core::ffi::c_int as isize)
                    + *sperc.offset(id as isize);
                max[2 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(i as isize))
                    .offset(2 as ::core::ffi::c_int as isize)
                    + *sperc.offset(id as isize);
                max[3 as ::core::ffi::c_int as usize] = *(*CGlobals::Gxyz.offset(i as isize))
                    .offset(3 as ::core::ffi::c_int as isize)
                    + *sperc.offset(id as isize);
                if min[1 as ::core::ffi::c_int as usize] < gmin[1 as ::core::ffi::c_int as usize] {
                    gmin[1 as ::core::ffi::c_int as usize] = min[1 as ::core::ffi::c_int as usize];
                }
                if min[2 as ::core::ffi::c_int as usize] < gmin[2 as ::core::ffi::c_int as usize] {
                    gmin[2 as ::core::ffi::c_int as usize] = min[2 as ::core::ffi::c_int as usize];
                }
                if min[3 as ::core::ffi::c_int as usize] < gmin[3 as ::core::ffi::c_int as usize] {
                    gmin[3 as ::core::ffi::c_int as usize] = min[3 as ::core::ffi::c_int as usize];
                }
                if max[1 as ::core::ffi::c_int as usize] > gmax[1 as ::core::ffi::c_int as usize] {
                    gmax[1 as ::core::ffi::c_int as usize] = max[1 as ::core::ffi::c_int as usize];
                }
                if max[2 as ::core::ffi::c_int as usize] > gmax[2 as ::core::ffi::c_int as usize] {
                    gmax[2 as ::core::ffi::c_int as usize] = max[2 as ::core::ffi::c_int as usize];
                }
                if max[3 as ::core::ffi::c_int as usize] > gmax[3 as ::core::ffi::c_int as usize] {
                    gmax[3 as ::core::ffi::c_int as usize] = max[3 as ::core::ffi::c_int as usize];
                }
            }
            i += 1;
        }
    }
    'port_c_scope_41332: {
        id = 1 as ::core::ffi::c_int;
        while id <= 3 as ::core::ffi::c_int {
            'port_c_scope_41573: {
                'port_c_scope_41574: {
                    i = 1 as ::core::ffi::c_int;
                    while i <= 3 as ::core::ffi::c_int {
                        'port_c_scope_41578: {
                            (*tv.offset(id as isize))[i as usize] = 0.0f64;
                        }
                        i += 1;
                    }
                }
            }
            id += 1;
        }
    }
    (*tv.offset(1 as ::core::ffi::c_int as isize))[1 as ::core::ffi::c_int as usize] =
        (gmax[1 as ::core::ffi::c_int as usize] - gmin[1 as ::core::ffi::c_int as usize]) * margin;
    (*tv.offset(2 as ::core::ffi::c_int as isize))[2 as ::core::ffi::c_int as usize] =
        (gmax[2 as ::core::ffi::c_int as usize] - gmin[2 as ::core::ffi::c_int as usize]) * margin;
    (*tv.offset(3 as ::core::ffi::c_int as isize))[3 as ::core::ffi::c_int as usize] =
        (gmax[3 as ::core::ffi::c_int as usize] - gmin[3 as ::core::ffi::c_int as usize]) * margin;
    if CGlobals::level_stdout >= 2 as ::core::ffi::c_int {
        'port_c_scope_41452: {
            printf(
                b"<Set_Cluster_UnitCell> to determine the unit cell, min and max includes effects of Rc\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
            );
            'port_c_scope_41454: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    printf(
                        b"<Set_Cluster_UnitCell> axis=%d min,max=%lf %lf\n\0" as *const u8
                            as *const ::core::ffi::c_char,
                        i,
                        gmin[i as usize] * unit,
                        gmax[i as usize] * unit,
                    );
                    i += 1;
                }
            }
        }
    }
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_41347: {
            printf(
                b"<Set_Cluster_UnitCell> automatically determied UnitCell(%s)\n<Set_Cluster_UnitCell> from atomic positions and Rc of PAOs (margin= %5.2lf%%)\n\0"
                    as *const u8 as *const ::core::ffi::c_char,
                unitstr[unitflag as usize],
                (margin - 1.0f64) * 100.0f64,
            );
            'port_c_scope_41349: {
                i = 1 as ::core::ffi::c_int;
                while i <= 3 as ::core::ffi::c_int {
                    'port_c_scope_41359: {
                        printf(
                            b"<Set_Cluster_UnitCell> %lf %lf %lf\n\0" as *const u8
                                as *const ::core::ffi::c_char,
                            (*tv.offset(i as isize))[1 as ::core::ffi::c_int as usize] * unit,
                            (*tv.offset(i as isize))[2 as ::core::ffi::c_int as usize] * unit,
                            (*tv.offset(i as isize))[3 as ::core::ffi::c_int as usize] * unit,
                        );
                    }
                    i += 1;
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
        }
    }
    free(sperc as *mut ::core::ffi::c_void);
}
#[no_mangle]
pub unsafe extern "C" fn divisible_cheker(mut N: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut i: ::core::ffi::c_int = 0;
    let mut po: ::core::ffi::c_int = 0;
    if N != 1 as ::core::ffi::c_int {
        'port_c_scope_51340: {
            po = 1 as ::core::ffi::c_int;
            'port_c_scope_51347: {
                i = 0 as ::core::ffi::c_int;
                while i < CGlobals::NfundamentalNum {
                    'port_c_scope_51351: {
                        if N != 1 as ::core::ffi::c_int
                            && N % CGlobals::fundamentalNum[i as usize] == 0 as ::core::ffi::c_int
                        {
                            'port_c_scope_51354: {
                                po = 0 as ::core::ffi::c_int;
                                N = N / CGlobals::fundamentalNum[i as usize];
                            }
                        }
                    }
                    i += 1;
                }
            }
        }
    } else {
        'port_c_scope_51341: {
            po = 0 as ::core::ffi::c_int;
        }
    }
    if po == 0 as ::core::ffi::c_int && N != 1 as ::core::ffi::c_int {
        'port_c_scope_51324: {
            divisible_cheker(N);
        }
    }
    if po == 0 as ::core::ffi::c_int {
        return 1 as ::core::ffi::c_int;
    } else {
        return 0 as ::core::ffi::c_int;
    };
}
#[no_mangle]
pub unsafe extern "C" fn Get_Euler_Rotation_Angle(
    mut zx: ::core::ffi::c_double,
    mut zy: ::core::ffi::c_double,
    mut zz: ::core::ffi::c_double,
    mut xx: ::core::ffi::c_double,
    mut xy: ::core::ffi::c_double,
    mut xz: ::core::ffi::c_double,
    mut alpha_r: *mut ::core::ffi::c_double,
    mut beta_r: *mut ::core::ffi::c_double,
    mut gamma_r: *mut ::core::ffi::c_double,
) {
    let mut norm: ::core::ffi::c_double = 0.;
    let mut coszx: ::core::ffi::c_double = 0.;
    let mut yx: ::core::ffi::c_double = 0.;
    let mut yy: ::core::ffi::c_double = 0.;
    let mut yz: ::core::ffi::c_double = 0.;
    let mut alpha: ::core::ffi::c_double = 0.;
    let mut beta: ::core::ffi::c_double = 0.;
    let mut gamma: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut numprocs: ::core::ffi::c_int = 0;
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_size(CGlobals::mpi_comm_level1, &raw mut numprocs);
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    *alpha_r = 0.0f64;
    *beta_r = 0.0f64;
    *gamma_r = 0.0f64;
    alpha = 0.0f64;
    beta = 0.0f64;
    gamma = 0.0f64;
    norm = sqrt(zx * zx + zy * zy + zz * zz);
    zx = zx / norm;
    zy = zy / norm;
    zz = zz / norm;
    norm = sqrt(xx * xx + xy * xy + xz * xz);
    xx = xx / norm;
    xy = xy / norm;
    xz = xz / norm;
    coszx = zx * xx + zy * xy + zz * xz;
    if fabs(coszx) > 1e-6f64 {
        'port_c_scope_19287: {
            if myid == Host_ID {
                'port_c_scope_19299: {
                    printf(
                        b"Error:WF  z-axis and x-axis are not orthogonal, please check it and try again.\n\0"
                            as *const u8 as *const ::core::ffi::c_char,
                    );
                }
            }
            MPI_Finalize();
            exit(0 as ::core::ffi::c_int);
        }
    }
    yx = zy * xz - zz * xy;
    yy = zz * xx - zx * xz;
    yz = zx * xy - zy * xx;
    norm = sqrt(yx * yx + yy * yy + yz * yz);
    yx = yx / norm;
    yy = yy / norm;
    yz = yz / norm;
    if fabs(fabs(zz) - 1.0f64) < 1e-6f64 {
        'port_c_scope_18948: {
            if zz > 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_19178: {
                    beta = 0.0f64;
                }
            } else {
                'port_c_scope_19179: {
                    beta = PI;
                }
            }
            gamma = 0.0f64;
            alpha = asin(xy / cos(beta));
            if xx / zz < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_19146: {
                    alpha = PI - alpha;
                }
            }
            if alpha < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_19131: {
                    alpha = 2.0f64 * PI + alpha;
                }
            }
        }
    } else {
        'port_c_scope_18949: {
            beta = acos(zz);
            tmp1 = sqrt(zx * zx + zy * zy);
            alpha = asin(zy / tmp1);
            if zx < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_19080: {
                    alpha = PI - alpha;
                }
            }
            if alpha < 0.0f64 {
                'port_c_scope_19066: {
                    alpha = 2.0f64 * PI + alpha;
                }
            }
            if fabs(fabs(-xz / sin(beta)) - 1.0f64) < 1e-5f64 {
                'port_c_scope_19008: {
                    if -xz / sin(beta) < 0.0f64 {
                        'port_c_scope_19027: {
                            gamma = PI;
                        }
                    } else {
                        'port_c_scope_19028: {
                            gamma = 0.0f64;
                        }
                    }
                }
            } else {
                'port_c_scope_19009: {
                    gamma = acos(-xz / sin(beta));
                }
            }
            tmp1 = -(xx - -xz / sin(beta) * zz * cos(alpha)) / sin(alpha);
            if tmp1 < 0 as ::core::ffi::c_int as ::core::ffi::c_double {
                'port_c_scope_18959: {
                    gamma = 2 as ::core::ffi::c_int as ::core::ffi::c_double * PI - gamma;
                }
            }
        }
    }
    *alpha_r = alpha;
    *beta_r = beta;
    *gamma_r = gamma;
    if myid == Host_ID {
        'port_c_scope_18850: {
            printf(
                b"z-axis %10.5f %10.5f %10.5f, x-axis %10.5f %10.5f %10.5f\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                zx,
                zy,
                zz,
                xx,
                xy,
                xz,
            );
            printf(
                b"y-axis %10.5f %10.5f %10.5f\n\0" as *const u8 as *const ::core::ffi::c_char,
                yx,
                yy,
                yz,
            );
            printf(
                b"Euler Angles are %10.5f, %10.5f, %10.5f.(in degree)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                alpha / PI * 180.0f64,
                beta / PI * 180.0f64,
                gamma / PI * 180.0f64,
            );
            printf(
                b"Euler Angles are %10.5f, %10.5f, %10.5f.(in rad)\n\0" as *const u8
                    as *const ::core::ffi::c_char,
                alpha,
                beta,
                gamma,
            );
        }
    }
}
#[no_mangle]
pub unsafe extern "C" fn Calc_Factorial(mut arg: ::core::ffi::c_int) -> ::core::ffi::c_int {
    let mut result: ::core::ffi::c_int = 0;
    let mut n: ::core::ffi::c_int = 0;
    result = 1 as ::core::ffi::c_int;
    if arg < 0 as ::core::ffi::c_int {
        'port_c_scope_18336: {
            printf(
                b"Error. For Calc_Factorial, positive integer is needed!\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            exit(0 as ::core::ffi::c_int);
        }
    }
    if arg == 0 as ::core::ffi::c_int || arg == 1 as ::core::ffi::c_int {
        'port_c_scope_18299: {
            result = 1 as ::core::ffi::c_int;
        }
    } else {
        'port_c_scope_18300: {
            'port_c_scope_18301: {
                n = arg;
                while n > 0 as ::core::ffi::c_int {
                    'port_c_scope_18305: {
                        result = n * result;
                    }
                    n -= 1;
                }
            }
        }
    }
    return result;
}
#[no_mangle]
pub unsafe extern "C" fn Get_Rotational_Matrix(
    mut alpha: ::core::ffi::c_double,
    mut beta: ::core::ffi::c_double,
    mut gamma: ::core::ffi::c_double,
    mut L: ::core::ffi::c_int,
    mut tmpRotMat: *mut [::core::ffi::c_double; 7],
) {
    let mut j: ::core::ffi::c_int = 0;
    let mut i: ::core::ffi::c_int = 0;
    let mut k: ::core::ffi::c_int = 0;
    let mut m: ::core::ffi::c_int = 0;
    let mut mp: ::core::ffi::c_int = 0;
    let mut jm: ::core::ffi::c_int = 0;
    let mut jmp: ::core::ffi::c_int = 0;
    let mut maxk: ::core::ffi::c_int = 0;
    let mut fac1: ::core::ffi::c_double = 0.;
    let mut tmp1: ::core::ffi::c_double = 0.;
    let mut tmp2: ::core::ffi::c_double = 0.;
    let mut fac2: ::core::ffi::c_double = 0.;
    let mut sumk: ::core::ffi::c_double = 0.;
    let vla = (2 as ::core::ffi::c_int * L + 1 as ::core::ffi::c_int) as usize;
    let vla_0 = (2 as ::core::ffi::c_int * L + 1 as ::core::ffi::c_int) as usize;
    let mut dj: Vec<::core::ffi::c_double> = ::std::vec::from_elem(0., vla * vla_0);
    let mut tmp3: ::core::ffi::c_double = 0.;
    let mut sumr: ::core::ffi::c_double = 0.;
    let mut sumi: ::core::ffi::c_double = 0.;
    let mut Dlm: [[dcomplex; 7]; 7] = [[dcomplex { r: 0., i: 0. }; 7]; 7];
    let mut RotMat_for_Real_Func: [[dcomplex; 7]; 7] = [[dcomplex { r: 0., i: 0. }; 7]; 7];
    let mut Umat: [[dcomplex; 7]; 7] = [[dcomplex { r: 0., i: 0. }; 7]; 7];
    let mut Utmp: [[dcomplex; 7]; 7] = [[dcomplex { r: 0., i: 0. }; 7]; 7];
    let mut Umat_inv: [[dcomplex; 7]; 7] = [[dcomplex { r: 0., i: 0. }; 7]; 7];
    let mut myid: ::core::ffi::c_int = 0;
    MPI_Comm_rank(CGlobals::mpi_comm_level1, &raw mut myid);
    j = L;
    'port_c_scope_14090: {
        jmp = 0 as ::core::ffi::c_int;
        while jmp < 7 as ::core::ffi::c_int {
            'port_c_scope_18520: {
                'port_c_scope_18521: {
                    jm = 0 as ::core::ffi::c_int;
                    while jm < 7 as ::core::ffi::c_int {
                        'port_c_scope_18525: {
                            Dlm[jmp as usize][jm as usize].r = 0.0f64;
                            Dlm[jmp as usize][jm as usize].i = 0.0f64;
                            RotMat_for_Real_Func[jmp as usize][jm as usize].r = 0.0f64;
                            RotMat_for_Real_Func[jmp as usize][jm as usize].i = 0.0f64;
                            Umat[jmp as usize][jm as usize].r = 0.0f64;
                            Umat[jmp as usize][jm as usize].i = 0.0f64;
                            Umat_inv[jmp as usize][jm as usize].r = 0.0f64;
                            Umat_inv[jmp as usize][jm as usize].i = 0.0f64;
                            (*tmpRotMat.offset(jmp as isize))[jm as usize] = 0.0f64;
                            if jmp == jm {
                                'port_c_scope_18537: {
                                    Dlm[jmp as usize][jm as usize].r = 1.0f64;
                                    RotMat_for_Real_Func[jmp as usize][jm as usize].r = 1.0f64;
                                }
                            }
                        }
                        jm += 1;
                    }
                }
            }
            jmp += 1;
        }
    }
    'port_c_scope_14091: {
        jmp = 0 as ::core::ffi::c_int;
        while jmp < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
            'port_c_scope_17967: {
                'port_c_scope_17968: {
                    jm = jmp;
                    while jm < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                        'port_c_scope_17972: {
                            mp = j - jmp;
                            m = j - jm;
                            tmp1 = (Calc_Factorial(j + m)
                                * Calc_Factorial(j - m)
                                * Calc_Factorial(j + mp)
                                * Calc_Factorial(j - mp))
                                as ::core::ffi::c_double;
                            fac1 = sqrt(tmp1);
                            if j - mp > j + m {
                                'port_c_scope_18402: {
                                    maxk = j + m;
                                }
                            } else {
                                'port_c_scope_18403: {
                                    maxk = j - mp;
                                }
                            }
                            sumk = 0.0f64;
                            'port_c_scope_17979: {
                                k = 0 as ::core::ffi::c_int;
                                while k <= maxk {
                                    'port_c_scope_18090: {
                                        tmp1 = (Calc_Factorial(j - mp - k)
                                            * Calc_Factorial(j + m - k)
                                            * Calc_Factorial(k + mp - m)
                                            * Calc_Factorial(k))
                                            as ::core::ffi::c_double;
                                        if fabs(cos(beta / 2.0f64)) < 1e-8f64
                                            && 2 as ::core::ffi::c_int * j + m
                                                - mp
                                                - 2 as ::core::ffi::c_int * k
                                                == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_18204: {
                                                tmp2 = 1.0f64;
                                            }
                                        } else {
                                            'port_c_scope_18205: {
                                                tmp2 = exp(log(fabs(cos(beta / 2.0f64)))
                                                    * (2 as ::core::ffi::c_int * j + m
                                                        - mp
                                                        - 2 as ::core::ffi::c_int * k)
                                                        as ::core::ffi::c_double);
                                            }
                                        }
                                        if fabs(sin(beta / 2.0f64)) < 1e-8f64
                                            && 2 as ::core::ffi::c_int * k + mp - m
                                                == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_18141: {
                                                tmp3 = 1.0f64;
                                            }
                                        } else {
                                            'port_c_scope_18142: {
                                                tmp3 = exp(log(fabs(sin(beta / 2.0f64)))
                                                    * (2 as ::core::ffi::c_int * k + mp - m)
                                                        as ::core::ffi::c_double);
                                            }
                                        }
                                        fac2 = tmp2 * tmp3 / tmp1;
                                        if (k + mp - m) % 2 as ::core::ffi::c_int
                                            == 0 as ::core::ffi::c_int
                                        {
                                            'port_c_scope_18097: {
                                                sumk = sumk + fac2;
                                            }
                                        } else {
                                            'port_c_scope_18098: {
                                                sumk = sumk - fac2;
                                            }
                                        }
                                    }
                                    k += 1;
                                }
                            }
                            *dj.as_mut_ptr()
                                .offset(jmp as isize * vla_0 as isize)
                                .offset(jm as isize) = sumk * fac1;
                            tmp1 = cos(mp as ::core::ffi::c_double * alpha
                                + m as ::core::ffi::c_double * gamma);
                            tmp2 = -sin(m as ::core::ffi::c_double * gamma
                                + mp as ::core::ffi::c_double * alpha);
                            Dlm[jmp as usize][jm as usize].r = *dj
                                .as_mut_ptr()
                                .offset(jmp as isize * vla_0 as isize)
                                .offset(jm as isize)
                                * tmp1;
                            Dlm[jmp as usize][jm as usize].i = *dj
                                .as_mut_ptr()
                                .offset(jmp as isize * vla_0 as isize)
                                .offset(jm as isize)
                                * tmp2;
                        }
                        jm += 1;
                    }
                }
            }
            jmp += 1;
        }
    }
    'port_c_scope_14092: {
        jmp = 0 as ::core::ffi::c_int;
        while jmp < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
            'port_c_scope_17711: {
                'port_c_scope_17712: {
                    jm = 0 as ::core::ffi::c_int;
                    while jm < jmp {
                        'port_c_scope_17716: {
                            mp = j - jmp;
                            m = j - jm;
                            if (mp - m) % 2 as ::core::ffi::c_int == 0 as ::core::ffi::c_int {
                                'port_c_scope_17876: {
                                    *dj.as_mut_ptr()
                                        .offset(jmp as isize * vla_0 as isize)
                                        .offset(jm as isize) = *dj
                                        .as_mut_ptr()
                                        .offset(jm as isize * vla_0 as isize)
                                        .offset(jmp as isize);
                                }
                            } else {
                                'port_c_scope_17877: {
                                    *dj.as_mut_ptr()
                                        .offset(jmp as isize * vla_0 as isize)
                                        .offset(jm as isize) = -*dj
                                        .as_mut_ptr()
                                        .offset(jm as isize * vla_0 as isize)
                                        .offset(jmp as isize);
                                }
                            }
                            tmp1 = cos(mp as ::core::ffi::c_double * alpha)
                                * cos(m as ::core::ffi::c_double * gamma)
                                - sin(mp as ::core::ffi::c_double * alpha)
                                    * sin(m as ::core::ffi::c_double * gamma);
                            tmp2 = -cos(mp as ::core::ffi::c_double * alpha)
                                * sin(m as ::core::ffi::c_double * gamma)
                                - sin(mp as ::core::ffi::c_double * alpha)
                                    * cos(m as ::core::ffi::c_double * gamma);
                            Dlm[jmp as usize][jm as usize].r = *dj
                                .as_mut_ptr()
                                .offset(jmp as isize * vla_0 as isize)
                                .offset(jm as isize)
                                * tmp1;
                            Dlm[jmp as usize][jm as usize].i = *dj
                                .as_mut_ptr()
                                .offset(jmp as isize * vla_0 as isize)
                                .offset(jm as isize)
                                * tmp2;
                        }
                        jm += 1;
                    }
                }
            }
            jmp += 1;
        }
    }
    match j {
        1 => {
            Umat[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                -1.0f64 / sqrt(2.0f64);
            Umat[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                -1.0f64 / sqrt(2.0f64);
            Umat[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 1.0f64;
            Umat[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r =
                1.0f64 / sqrt(2.0f64);
            Umat[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i =
                -1.0f64 / sqrt(2.0f64);
            Umat[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i = 0.0f64;
        }
        2 => {
            Umat[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                1.0f64 / sqrt(2.0f64);
            Umat[0 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i =
                1.0f64 / sqrt(2.0f64);
            Umat[0 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[0 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].r =
                -1.0f64 / sqrt(2.0f64);
            Umat[1 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[1 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].i =
                -1.0f64 / sqrt(2.0f64);
            Umat[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r = 1.0f64;
            Umat[2 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[2 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].r =
                1.0f64 / sqrt(2.0f64);
            Umat[3 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[3 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].i =
                -1.0f64 / sqrt(2.0f64);
            Umat[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[4 as ::core::ffi::c_int as usize][0 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[4 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].r =
                1.0f64 / sqrt(2.0f64);
            Umat[4 as ::core::ffi::c_int as usize][1 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[4 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[4 as ::core::ffi::c_int as usize][2 as ::core::ffi::c_int as usize].i =
                -1.0f64 / sqrt(2.0f64);
            Umat[4 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[4 as ::core::ffi::c_int as usize][3 as ::core::ffi::c_int as usize].i = 0.0f64;
            Umat[4 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].r = 0.0f64;
            Umat[4 as ::core::ffi::c_int as usize][4 as ::core::ffi::c_int as usize].i = 0.0f64;
        }
        3 | _ => {}
    }
    'port_c_scope_14095: {
        jmp = 0 as ::core::ffi::c_int;
        while jmp < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
            'port_c_scope_14686: {
                'port_c_scope_14687: {
                    jm = 0 as ::core::ffi::c_int;
                    while jm < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                        'port_c_scope_14691: {
                            Umat_inv[jmp as usize][jm as usize].r =
                                Umat[jm as usize][jmp as usize].r;
                            Umat_inv[jmp as usize][jm as usize].i =
                                -Umat[jm as usize][jmp as usize].i;
                        }
                        jm += 1;
                    }
                }
            }
            jmp += 1;
        }
    }
    'port_c_scope_14096: {
        jmp = 0 as ::core::ffi::c_int;
        while jmp < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
            'port_c_scope_14492: {
                'port_c_scope_14493: {
                    jm = 0 as ::core::ffi::c_int;
                    while jm < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                        'port_c_scope_14497: {
                            sumr = 0.0f64;
                            sumi = 0.0f64;
                            'port_c_scope_14500: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                                    'port_c_scope_14532: {
                                        sumr = sumr
                                            + Umat_inv[jmp as usize][i as usize].r
                                                * Dlm[jm as usize][i as usize].r
                                            - Umat_inv[jmp as usize][i as usize].i
                                                * Dlm[jm as usize][i as usize].i;
                                        sumi = sumi
                                            + Umat_inv[jmp as usize][i as usize].r
                                                * Dlm[jm as usize][i as usize].i
                                            + Umat_inv[jmp as usize][i as usize].i
                                                * Dlm[jm as usize][i as usize].r;
                                    }
                                    i += 1;
                                }
                            }
                            Utmp[jmp as usize][jm as usize].r = sumr;
                            Utmp[jmp as usize][jm as usize].i = sumi;
                        }
                        jm += 1;
                    }
                }
            }
            jmp += 1;
        }
    }
    'port_c_scope_14097: {
        jmp = 0 as ::core::ffi::c_int;
        while jmp < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
            'port_c_scope_14295: {
                'port_c_scope_14296: {
                    jm = 0 as ::core::ffi::c_int;
                    while jm < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                        'port_c_scope_14300: {
                            sumr = 0.0f64;
                            sumi = 0.0f64;
                            'port_c_scope_14303: {
                                i = 0 as ::core::ffi::c_int;
                                while i < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                                    'port_c_scope_14337: {
                                        sumr = sumr
                                            + Utmp[jmp as usize][i as usize].r
                                                * Umat[i as usize][jm as usize].r
                                            - Utmp[jmp as usize][i as usize].i
                                                * Umat[i as usize][jm as usize].i;
                                        sumi = sumi
                                            + Utmp[jmp as usize][i as usize].r
                                                * Umat[i as usize][jm as usize].i
                                            + Utmp[jmp as usize][i as usize].i
                                                * Umat[i as usize][jm as usize].r;
                                    }
                                    i += 1;
                                }
                            }
                            RotMat_for_Real_Func[jmp as usize][jm as usize].r = sumr;
                            RotMat_for_Real_Func[jmp as usize][jm as usize].i = sumi;
                        }
                        jm += 1;
                    }
                }
            }
            jmp += 1;
        }
    }
    'port_c_scope_14098: {
        jmp = 0 as ::core::ffi::c_int;
        while jmp < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
            'port_c_scope_14190: {
                'port_c_scope_14191: {
                    jm = 0 as ::core::ffi::c_int;
                    while jm < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                        'port_c_scope_14195: {
                            if fabs(RotMat_for_Real_Func[jmp as usize][jm as usize].i) > 1e-8f64 {
                                'port_c_scope_14220: {
                                    if myid == Host_ID {
                                        'port_c_scope_14232: {
                                            printf(
                                                b"ERROR:WF The rotational matrix should be real.mp=%i,m=%i\n\0"
                                                    as *const u8 as *const ::core::ffi::c_char,
                                                j - jmp,
                                                j - jm,
                                            );
                                        }
                                    }
                                    MPI_Finalize();
                                    exit(0 as ::core::ffi::c_int);
                                }
                            }
                            (*tmpRotMat.offset(jmp as isize))[jm as usize] =
                                RotMat_for_Real_Func[jmp as usize][jm as usize].r;
                        }
                        jm += 1;
                    }
                }
            }
            jmp += 1;
        }
    }
    if myid == Host_ID && (0 as ::core::ffi::c_int) < CGlobals::level_stdout {
        'port_c_scope_14101: {
            printf(
                b"Final matrix for real functional rotation:\n\0" as *const u8
                    as *const ::core::ffi::c_char,
            );
            'port_c_scope_14103: {
                jmp = 0 as ::core::ffi::c_int;
                while jmp < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                    'port_c_scope_14113: {
                        'port_c_scope_14114: {
                            jm = 0 as ::core::ffi::c_int;
                            while jm < 2 as ::core::ffi::c_int * j + 1 as ::core::ffi::c_int {
                                'port_c_scope_14124: {
                                    printf(
                                        b"%10.6f  \0" as *const u8 as *const ::core::ffi::c_char,
                                        RotMat_for_Real_Func[jmp as usize][jm as usize].r,
                                    );
                                }
                                jm += 1;
                            }
                        }
                        printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
                    }
                    jmp += 1;
                }
            }
            printf(b"\n\0" as *const u8 as *const ::core::ffi::c_char);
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
    pub(super) static mut NfundamentalNum: ::core::ffi::c_int = 4 as ::core::ffi::c_int;
    pub(super) static mut fundamentalNum: [::core::ffi::c_int; 4] = [
        2 as ::core::ffi::c_int,
        3 as ::core::ffi::c_int,
        5 as ::core::ffi::c_int,
        7 as ::core::ffi::c_int,
    ];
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
        pub(super) static mut Rp: *mut dcomplex;
    }
    unsafe extern "C" {
        pub(super) static mut zp: *mut dcomplex;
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
        pub(super) static mut Right_tv: [[::core::ffi::c_double; 4]; 4];
    }
    unsafe extern "C" {
        pub(super) static mut Left_tv: [[::core::ffi::c_double; 4]; 4];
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
        pub(super) static mut CN_Error: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Original_E_Temp: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut FCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut BCR: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNO_Occ_Cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut orderN_LNO_Buffer: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele1: ::core::ffi::c_double;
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
        pub(super) static mut GP: ::core::ffi::c_double;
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
        pub(super) static mut Uele_IS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_IS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS1: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uxc0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Uele_OS0: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Unl: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Ukin: ::core::ffi::c_double;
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
        pub(super) static mut Ucc: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_Total_Charge: ::core::ffi::c_double;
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
        pub(super) static mut Ucoh: ::core::ffi::c_double;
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
        pub(super) static mut Min_Mixing_weight: ::core::ffi::c_double;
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
        pub(super) static mut Total_Num_Electrons: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut VNA_reduce_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut system_charge: ::core::ffi::c_double;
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
        pub(super) static mut LastBoxCenterZ: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LastBoxCenterY: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Vol2: ::core::ffi::c_double;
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
        pub(super) static mut Finite_Elements_Ecut: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut rcut_FEB: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut Grid_Ecut: ::core::ffi::c_double;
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
        pub(super) static mut IntScale: [::core::ffi::c_int; 30];
    }
    unsafe extern "C" {
        pub(super) static mut NumScale: [::core::ffi::c_int; 30];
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
        pub(super) static mut TempQ: ::core::ffi::c_double;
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
        pub(super) static mut AtomGr: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_AtGr: ::core::ffi::c_int;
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
        pub(super) static mut EKC_core_size_max: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SP_PEV: ::core::ffi::c_int;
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
        pub(super) static mut num_HOMOs: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut force_flag: ::core::ffi::c_int;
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
        pub(super) static mut StressConsistency_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut stress_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_cellopt_flag: ::core::ffi::c_int;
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
        pub(super) static mut way_of_kpoint: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut num_non_eq_kpt: ::core::ffi::c_int;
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
        pub(super) static mut Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Kspace_grid3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_RENZOKU: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_NormK: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut DFTSCF_loop: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Av_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MD_IterNumber: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Mixing_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut T_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut IS_switch: ::core::ffi::c_int;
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
        pub(super) static mut SpinP_switch_RestartFiles: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpinP_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut real_SpeciesNum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SpeciesNum: ::core::ffi::c_int;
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
        pub(super) static mut Hub_U_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_Enhance_OrbPol: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_U_occupation: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_OrbM_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MPI_tunedgrid_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Voronoi_Charge_flag: ::core::ffi::c_int;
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
        pub(super) static mut Polarization_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Calc_ABC_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut global_T_knum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCO_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Zeeman_NCS_switch: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut atomnum: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut dste_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut POLES: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Ngrid_fixed_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut scf_eigen_lib_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut rlmax: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Solver: ::core::ffi::c_int;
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
        pub(super) static mut KrylovH_order: ::core::ffi::c_int;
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
        pub(super) static mut Max_OneD_Grids: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_NumOLG: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_GridN_Atom: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Nd: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CellNN_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_TGN_EH0: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_AB2CA_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B_CA2CB_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_S: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_B2D_R: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut NN_A2B_R: ::core::ffi::c_int;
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
        pub(super) static mut monitoring_memory_usage: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut memoryusage_fileout: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EveryPulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut SCF_Control_Temp: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Pulay_SCF_original: ::core::ffi::c_int;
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
        pub(super) static mut RCnt_switch: ::core::ffi::c_int;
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
        pub(super) static mut NOHS_C: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ProExpn_VNA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut BufferL_ProVNA: ::core::ffi::c_int;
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
        pub(super) static mut empty_states_orbitals_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut empty_states_orbitals_sidx: ::core::ffi::c_int;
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
        pub(super) static mut Max_Force: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut W_OrthoNorm: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut GridVol: ::core::ffi::c_double;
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
        pub(super) static mut CWF_Guiding_Orbital: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_CWF_Grouped_Atoms: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CWF_Calc: ::core::ffi::c_int;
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
        pub(super) static mut CWF_Grouped_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut cwf2w90_output_flag: ::core::ffi::c_int;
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
        pub(super) static mut LNAO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_Atoms: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNAO_pops: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_Atoms: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_num: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_calc_flag: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_coes: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_H: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut LNBO_pops: *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut EGAC_Npoles_f: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles_CF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut EGAC_Npoles: ::core::ffi::c_int;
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
        pub(super) static mut Indx_Snd_GA_EGAC: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Indx_Rcv_GA_EGAC: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut RMI1_EGAC: *mut *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut G2M_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut RMI2_EGAC: *mut *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Num_Snd_DM_EGAC: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Num_Rcv_DM_EGAC: *mut ::core::ffi::c_int;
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
        pub(super) static mut DM_Snd_EGAC: *mut *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut OLP_EGAC: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Wannier_Readin_Overlap_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Readin_Projection_Matrix: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Wannier_Output_kmesh: ::core::ffi::c_int;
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
        pub(super) static mut qgrid_Rec_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_V_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVals_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut SVecs_U_Coulomb: *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut slater_ratio: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut dc_Type: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Nmul: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Yukawa_on: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Hub_Type: ::core::ffi::c_int;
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
        pub(super) static mut J: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F0: [::core::ffi::c_double; 30];
    }
    unsafe extern "C" {
        pub(super) static mut Slater_F2: [::core::ffi::c_double; 30];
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
        pub(super) static mut NAO_ene_level: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_coefficient: *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NAO_partial_pop: *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_a: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NBOs_Coef_b: *mut *mut *mut *mut ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut NHOs_Coef: *mut *mut *mut *mut ::core::ffi::c_double;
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
        pub(super) static mut Rcv_GAN_NAO: *mut *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_GAN_NAO: *mut *mut ::core::ffi::c_int;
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
        pub(super) static mut Rcv_HFS_Size_NAO: *mut ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Snd_HFS_Size_NAO: *mut ::core::ffi::c_int;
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
        pub(super) static mut MatomnumF: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut MatomnumS: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut Max_Matomnum: ::core::ffi::c_int;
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
        pub(super) static mut My_NumGridB_AB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CA: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridB_CB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridD: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_Max_NumGridB: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut My_NumGridC: ::core::ffi::c_int;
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
        pub(super) static mut n2_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n3_CN_DFT_D: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut n1_CN_DFT_D: ::core::ffi::c_int;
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
        pub(super) static mut unfold_ubound: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut unfold_lbound: ::core::ffi::c_double;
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
        pub(super) static mut ictxt1_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_2: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_2: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF1: ::core::ffi::c_int;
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
        pub(super) static mut ictxt1_CWF2: ::core::ffi::c_int;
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
        pub(super) static mut na_cols_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut na_rows_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF3: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF3: ::core::ffi::c_int;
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
        pub(super) static mut np_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut nblk_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut np_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_rows_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut na_cols_max_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_pcol_CWF4: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF4: ::core::ffi::c_int;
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
        pub(super) static mut my_pcol_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut my_prow_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut bhandle1_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt2_CWF5: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut ictxt1_CWF5: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_Kspace_grid1: ::core::ffi::c_int;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_Kspace_grid2: ::core::ffi::c_int;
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
        pub(super) static mut CDDF_analysis_cutoff: ::core::ffi::c_double;
    }
    unsafe extern "C" {
        pub(super) static mut CDDF_analysis_energy: ::core::ffi::c_double;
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
    pub static mut DMmu: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut iDMmu: *mut *mut *mut *mut *mut ::core::ffi::c_double =
        ::core::ptr::null::<*mut *mut *mut *mut ::core::ffi::c_double>()
            as *mut *mut *mut *mut *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut flag_export_DM: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut way_of_kpoint_DM: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut num_kpt_DM: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut DM_KGrids1: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut DM_KGrids2: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut DM_KGrids3: *mut ::core::ffi::c_double =
        ::core::ptr::null::<::core::ffi::c_double>() as *mut ::core::ffi::c_double;
    #[no_mangle]
    pub static mut flag_energy_range_DM: ::core::ffi::c_int = 0;
    #[no_mangle]
    pub static mut DM_energy_range: [::core::ffi::c_double; 2] = [0.; 2];
    #[no_mangle]
    pub static mut DM_energy_broadening: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut DM_energy_broadening_lower: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut DM_energy_broadening_upper: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut DM_tilde_Beta_upper: ::core::ffi::c_double = 0.;
    #[no_mangle]
    pub static mut DM_tilde_Beta_lower: ::core::ffi::c_double = 0.;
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
